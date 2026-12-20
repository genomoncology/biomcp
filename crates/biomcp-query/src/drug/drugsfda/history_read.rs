//! Read and classify archived Drugs@FDA labels within the per-call PDF budget.
use super::history_timeline::Version;
use super::label_sections::{self, Found};
use super::label_text;
use biomcp_adapters::{drugsfda as source, pdf};
use biomcp_fetch::{Leg, RequestError};
use biomcp_types::{LabelHistorySection, LabelVersionState as State, PdfTextState};
use std::collections::BTreeMap;

/// Most label PDFs one call reads: halving reads about log2(n) + 2 of n versions, 9 for
/// Keytruda's 102, and reading in order stops here.
pub(crate) const MOST_READS: usize = biomcp_types::DrugLabelHistory::MAX_READS;

/// Why a call stopped opening labels before its search finished.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Stop {
    /// The per-call bound on label PDFs, or the caller's lower limit.
    Reads,
    /// Under a second of the call's time was left.
    Time,
    /// The hosted PDF reader was busy.
    Busy,
}

/// What reading one version found.
pub(super) struct Opened {
    pub(super) state: State,
    pub(super) matched_section: Option<LabelHistorySection>,
    pub(super) read_sections: Vec<LabelHistorySection>,
    pub(super) unread_sections: Vec<LabelHistorySection>,
    pub(super) private_use: bool,
    pub(super) heading: Option<String>,
    pub(super) sentences: Vec<String>,
}

impl Opened {
    /// Read well enough to say whether the section holds the text.
    pub(super) fn usable(&self) -> bool {
        matches!(
            self.state,
            State::Match | State::NoMatch | State::SectionAbsent
        )
    }
    /// Unread, so it may hide the change: not usable and not a document that is not a label.
    pub(super) fn gap(&self) -> bool {
        !self.state.read()
    }
}

pub(super) struct Search<'a, 'b> {
    pub(super) leg: &'a Leg<'b>,
    pub(super) versions: &'a [Version],
    pub(super) finds: &'a [biodata::Text],
    pub(super) sections: &'a [LabelHistorySection],
    pub(super) opened: BTreeMap<usize, Opened>,
    /// The read bound or the time limit stopped the search before it finished.
    pub(super) stopped: bool,
    /// The first cause that stopped it.
    pub(super) why: Option<Stop>,
    pub(super) pdf_busy: bool,
    pub(super) coverage_gap: bool,
    pub(super) limit: usize,
    pub(super) windowed: bool,
    pub(super) omitted_earlier: bool,
}

impl Search<'_, '_> {
    /// Open version `at` once; false when the read bound or the time limit is spent.
    pub(super) fn open(&mut self, at: usize) -> bool {
        if self.pdf_busy {
            return false;
        }
        if self.opened.contains_key(&at) {
            return true;
        }
        let Some(version) = self.versions.get(at) else {
            return false;
        };
        // A read needs time to fetch and parse; with under a second left, stop and say so.
        let spent = if self.opened.len() >= self.limit {
            Some(Stop::Reads)
        } else if self.leg.remaining() < std::time::Duration::from_secs(1) {
            Some(Stop::Time)
        } else {
            None
        };
        if spent.is_some() {
            self.stopped = true;
            self.why = self.why.or(spent);
            return false;
        }
        let result = version
            .label
            .as_ref()
            .map(|url| pdf::label(self.leg, &source::DOCUMENTS, url));
        let opened = match result {
            Some(Ok((text, body))) => self.searched(text.state, body.as_str()),
            Some(Err(RequestError::Source(error)))
                if error.reason == biomcp_types::Reason::LocalQuota =>
            {
                self.pdf_busy = true;
                self.stopped = true;
                self.why = self.why.or(Some(Stop::Busy));
                return false;
            }
            _ => state(State::NotFetched),
        };
        self.opened.insert(at, opened);
        true
    }

    fn searched(&self, read: PdfTextState, body: &str) -> Opened {
        let partial = read == PdfTextState::Partial;
        match read {
            PdfTextState::Text | PdfTextState::Partial => {}
            PdfTextState::NoText => return state(State::NoText),
            PdfTextState::TooLarge => return state(State::TooLarge),
            PdfTextState::Garbled => return state(State::Garbled),
            PdfTextState::Unsupported => return state(State::Unsupported),
            PdfTextState::Damaged => return state(State::Damaged),
            PdfTextState::Refused => return state(State::Refused),
        }
        let cleaned = label_text::clean(body);
        let flat = label_text::flatten(&cleaned);
        // A scan holds FDA's stamp alone, which the cleaning took out.
        if flat
            .chars()
            .filter(|c| c.is_alphabetic())
            .nth(200)
            .is_none()
        {
            return state(State::NoText);
        }
        if let [section] = self.sections {
            return self.searched_section(partial, &flat, *section, false);
        }
        self.searched_many(partial, &flat)
    }

    fn searched_many(&self, partial: bool, flat: &str) -> Opened {
        let mut saw_not_prescribing = true;
        let mut unread_state: Option<State> = None;
        let mut saw_no_match = false;
        let mut read_sections = Vec::new();
        let mut unread_sections = Vec::new();
        for &section in self.sections {
            let outcome = self.searched_section(partial, flat, section, true);
            if outcome.state == State::Match {
                return outcome;
            }
            if outcome.state != State::NotPrescribingInformation {
                saw_not_prescribing = false;
            }
            match outcome.state {
                State::SectionNotBounded
                | State::PrivateUse
                | State::Partial
                | State::OlderFormat => {
                    unread_state = Some(higher_unread(unread_state, outcome.state));
                    unread_sections.push(section);
                }
                State::NoMatch => {
                    saw_no_match = true;
                    read_sections.push(section);
                }
                State::SectionAbsent => read_sections.push(section),
                _ => {}
            }
        }
        if saw_not_prescribing {
            return state(State::NotPrescribingInformation);
        }
        if let Some(summary_state) = unread_state {
            let partial_read = !read_sections.is_empty();
            return Opened {
                read_sections: if partial_read {
                    read_sections
                } else {
                    Vec::new()
                },
                unread_sections: if partial_read {
                    unread_sections
                } else {
                    Vec::new()
                },
                ..state(summary_state)
            };
        }
        let summary_state = if saw_no_match {
            State::NoMatch
        } else {
            State::SectionAbsent
        };
        Opened {
            read_sections,
            ..state(summary_state)
        }
    }

    fn searched_section(
        &self,
        partial: bool,
        flat: &str,
        target: LabelHistorySection,
        record_section: bool,
    ) -> Opened {
        let (section, whole) = match label_sections::find(flat, target) {
            Found::Section(section) => (section, true),
            Found::Title(title) => (title, false),
            Found::Absent if partial => return state(State::Partial),
            Found::Absent => return state(State::SectionAbsent),
            Found::Unbounded => return state(State::SectionNotBounded),
            Found::NotPrescribing => return state(State::NotPrescribingInformation),
            Found::Older => return state(State::OlderFormat),
        };
        let hits = label_text::hits(&section, self.finds);
        let private_use = section.chars().any(pdf::is_private_use);
        let Some(&at) = hits.first() else {
            if !whole {
                return state(State::SectionNotBounded);
            }
            if private_use {
                return state(State::PrivateUse);
            }
            return state(if partial {
                State::Partial
            } else {
                State::NoMatch
            });
        };
        Opened {
            state: State::Match,
            matched_section: record_section.then_some(target),
            read_sections: Vec::new(),
            unread_sections: Vec::new(),
            private_use,
            heading: super::label_contents::subheading(flat, &section, at),
            sentences: label_text::sentences(&section, &hits),
        }
    }

    pub(super) fn get(&self, at: usize) -> Option<&Opened> {
        self.opened.get(&at)
    }
}

fn higher_unread(current: Option<State>, next: State) -> State {
    let rank = |s| match s {
        State::SectionNotBounded => 4,
        State::PrivateUse => 3,
        State::Partial => 2,
        State::OlderFormat => 1,
        _ => 0,
    };
    match current {
        Some(prev) if rank(prev) >= rank(next) => prev,
        _ => next,
    }
}

fn state(state: State) -> Opened {
    Opened {
        state,
        matched_section: None,
        read_sections: Vec::new(),
        unread_sections: Vec::new(),
        private_use: false,
        heading: None,
        sentences: Vec::new(),
    }
}

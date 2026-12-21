//! The rows of one disease search page. The list is the terms named exactly as typed in the
//! selected ontology, then OLS's listing without them, and a page's offset is a row of that
//! list (1439). Every OLS read is at most one 50-row reply.
use biomcp_adapters::ols::SearchPage;
use biomcp_fetch::RequestError;
use biomcp_types::{DiseaseHeader, DiseaseSearch, Problem};

/// OLS's largest reply, and the block in which a later page reads the listing.
const BLOCK: u32 = 50;

/// One page of the list, and what the reply states about OLS's listing.
pub(super) struct Listing {
    pub(super) items: Vec<DiseaseHeader>,
    pub(super) total: u64,
    pub(super) next: Option<u32>,
    pub(super) native_total: u64,
    /// Whether OLS returned any row.
    pub(super) received: bool,
    /// The start, size and rows received of a read OLS answered short.
    pub(super) short: Option<(u32, u32, u32)>,
    pub(super) problems: Vec<Problem>,
}

/// Read one page. Without named terms the page is OLS's own page. With them, the first page
/// reads its own rows; a later page reads 50-row blocks from OLS's first row until it has seen
/// every named term in the listing, usually in the first block, because until then it cannot
/// tell which listing rows the named terms took. After that a list row is the listing row of
/// the same number, so the page reads only the blocks that hold its rows. Replies are cached
/// for a day, so pages walked in order read each block from OLS once.
pub(super) fn read(
    query: &DiseaseSearch,
    lead: &[DiseaseHeader],
    search: impl FnMut(u32, u32) -> Result<SearchPage, RequestError>,
) -> Result<Listing, RequestError> {
    let mut reader = Reader {
        lead,
        offset: query.offset(),
        limit: query.limit() as usize,
        search,
        items: lead
            .iter()
            .skip(query.offset() as usize)
            .take(query.limit() as usize)
            .cloned()
            .collect(),
        seen: 0,
        row: lead.len() as u64,
        read_to: 0,
        native_total: None,
        received: false,
        short: None,
        problems: Vec::new(),
    };
    if lead.is_empty() {
        let rows = reader.fetch(reader.offset, query.limit())?;
        reader.items.extend(rows);
    } else {
        reader.in_order()?;
        if reader.seen == lead.len() {
            reader.placed()?;
        }
    }
    Ok(reader.finish())
}

struct Reader<'a, F> {
    lead: &'a [DiseaseHeader],
    offset: u32,
    limit: usize,
    search: F,
    items: Vec<DiseaseHeader>,
    /// Named terms met in the listing so far.
    seen: usize,
    /// The list row of the next listing row read in order.
    row: u64,
    /// Listing rows read in order from the first.
    read_to: u64,
    native_total: Option<u64>,
    received: bool,
    short: Option<(u32, u32, u32)>,
    problems: Vec<Problem>,
}

impl<F: FnMut(u32, u32) -> Result<SearchPage, RequestError>> Reader<'_, F> {
    fn fetch(&mut self, start: u32, rows: u32) -> Result<Vec<DiseaseHeader>, RequestError> {
        let page = (self.search)(start, rows)?;
        let (total, received) = (page.total, page.received);
        if self.short.is_none()
            && biomcp_adapters::native_page_short(start, rows, Some(total), received)
        {
            self.short = Some((start, rows, received));
        }
        self.native_total = Some(total);
        self.received |= received > 0;
        let rows = page.into_display_rows();
        self.problems.extend(rows.problems);
        Ok(rows.value)
    }

    fn named(&self, row: &DiseaseHeader) -> bool {
        row.concept.id.is_some()
            && self
                .lead
                .iter()
                .any(|term| term.concept.id == row.concept.id)
    }

    fn take(&mut self, row: DiseaseHeader, at: u64) {
        if at >= u64::from(self.offset) && self.items.len() < self.limit {
            self.items.push(row);
        }
    }

    /// Read the listing in order from its first row until every named term has been met, the
    /// page is full, or the listing ends. The first page reads only its own rows.
    fn in_order(&mut self) -> Result<(), RequestError> {
        loop {
            let started = self.native_total.is_some();
            if started && (self.seen == self.lead.len() || self.items.len() == self.limit) {
                return Ok(());
            }
            if self.native_total.is_some_and(|total| self.read_to >= total) {
                return Ok(());
            }
            let size = if self.offset == 0 {
                self.limit as u32
            } else {
                BLOCK
            };
            let rows = self.fetch(self.read_to as u32, size)?;
            if rows.is_empty() {
                return Ok(());
            }
            self.read_to += rows.len() as u64;
            for row in rows {
                if self.named(&row) {
                    self.seen += 1;
                } else {
                    let at = self.row;
                    self.row += 1;
                    self.take(row, at);
                }
            }
        }
    }

    /// Every named term has been met, so list row N is listing row N from here on: read the
    /// blocks that hold the page's remaining rows.
    fn placed(&mut self) -> Result<(), RequestError> {
        while self.items.len() < self.limit {
            let need = (u64::from(self.offset) + self.items.len() as u64).max(self.row);
            if self.native_total.is_some_and(|total| need >= total) {
                return Ok(());
            }
            let start = need / u64::from(BLOCK) * u64::from(BLOCK);
            let before = self.items.len();
            let rows = self.fetch(start as u32, BLOCK)?;
            for (at, row) in (start..).zip(rows) {
                if at >= need && !self.named(&row) {
                    self.take(row, at);
                }
            }
            if self.items.len() == before {
                return Ok(());
            }
        }
        Ok(())
    }

    fn finish(self) -> Listing {
        let native_total = self.native_total.unwrap_or(0);
        let (lead, seen) = (self.lead.len() as u64, self.seen as u64);
        // Read in order to its end, the listing shows which named terms it lacks; they add to
        // its total. Otherwise the named terms not yet met are counted as listed.
        let whole = lead > 0 && self.read_to >= native_total;
        let total = if whole {
            native_total + lead.saturating_sub(seen)
        } else {
            native_total
        };
        let end = u64::from(self.offset) + self.items.len() as u64;
        let more = end < total || (!whole && seen < lead);
        Listing {
            next: (more && !self.items.is_empty()).then(|| self.offset + self.items.len() as u32),
            items: self.items,
            total,
            native_total,
            received: self.received,
            short: self.short,
            problems: self.problems,
        }
    }
}

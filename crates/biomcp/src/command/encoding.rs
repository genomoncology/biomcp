//! Choose one reply representation for its consumer before serialization.
use serde_json::Value;
use std::{
    ffi::OsString,
    io::{self, IsTerminal},
};

#[derive(Clone, Copy)]
pub(crate) enum Encoding {
    /// Nobody chose a format: JSON, except that help in a terminal is plain text.
    Unchosen,
    Json,
    Markdown,
    Mcp,
}

enum Payload {
    Bytes(Vec<u8>),
    Value(Value),
}
pub(crate) struct Outcome {
    payload: Payload,
    pub(crate) status: crate::exit::Status,
    pub(crate) encoding: Encoding,
    pub(crate) diagnostic: Option<String>,
}
impl Outcome {
    /// Call after any research projection has read all the exact get targets.
    pub(crate) fn bound_choices(&mut self) -> io::Result<()> {
        if let Some(steps) = self
            .value_mut()?
            .get_mut("next")
            .and_then(Value::as_array_mut)
        {
            super::steps::bound_choices(steps, |step| {
                step.get("kind").and_then(Value::as_str)
                    == Some(biomcp_types::StepKind::Disambiguate.as_str())
            });
        }
        Ok(())
    }

    pub(crate) fn bytes(&self) -> io::Result<&[u8]> {
        match &self.payload {
            Payload::Bytes(bytes) => Ok(bytes),
            Payload::Value(_) => Err(io::Error::other("MCP reply has no CLI bytes")),
        }
    }
    pub(crate) fn value(&self) -> io::Result<&Value> {
        match &self.payload {
            Payload::Value(value) => Ok(value),
            Payload::Bytes(_) => Err(io::Error::other("CLI reply has no MCP value")),
        }
    }
    pub(crate) fn value_mut(&mut self) -> io::Result<&mut Value> {
        match &mut self.payload {
            Payload::Value(value) => Ok(value),
            Payload::Bytes(_) => Err(io::Error::other("CLI reply has no MCP value")),
        }
    }
}
impl Encoding {
    pub(crate) fn is_mcp(self) -> bool {
        matches!(self, Self::Mcp)
    }

    pub(crate) fn cli(
        root: &clap::Command,
        settings: &crate::config::Settings,
        args: &[OsString],
    ) -> Self {
        let (format, _) = crate::grammar::presentation(root, args).unwrap_or_default();
        Self::from_format(format.or_else(|| crate::config::format(settings)))
    }

    pub(crate) fn from_format(format: Option<crate::grammar::Format>) -> Self {
        match format {
            Some(crate::grammar::Format::Md) => Self::Markdown,
            Some(crate::grammar::Format::Json) => Self::Json,
            None => Self::Unchosen,
        }
    }
    /// The width of a plain help page, when a person at a terminal reads this reply.
    pub(crate) fn help_width(self) -> Option<usize> {
        matches!(self, Self::Unchosen)
            .then(terminal_width)
            .flatten()
    }
    pub(crate) fn text(self, text: String) -> Outcome {
        Outcome {
            payload: Payload::Bytes(text.into_bytes()),
            status: crate::exit::Status::Success,
            encoding: self,
            diagnostic: None,
        }
    }
    pub(crate) fn usage(self, mut error: biomcp_types::UsageError) -> io::Result<Outcome> {
        if matches!(self, Self::Mcp)
            && let biomcp_types::UsageError::Arguments(arguments) = &mut error
        {
            for step in &mut arguments.next {
                // The local source list is a CLI command. MCP exposes the source list as help.
                if matches!(step.args.as_ref(), [verb, leaf] if &**verb == "source" && &**leaf == "list")
                {
                    step.args = ["help".into(), "sources".into()].into();
                }
            }
        }
        self.encode(
            biomcp_types::ErrorEnvelope::from(error),
            crate::exit::Status::Usage,
        )
    }
    pub(crate) fn encode(
        self,
        reply: impl serde::Serialize,
        status: crate::exit::Status,
    ) -> io::Result<Outcome> {
        self.render(reply, status, None)
    }
    pub(crate) fn encode_help(
        self,
        reply: impl serde::Serialize,
        documentation: &str,
    ) -> io::Result<Outcome> {
        self.render(reply, crate::exit::Status::Success, Some(documentation))
    }
    fn render(
        self,
        reply: impl serde::Serialize,
        status: crate::exit::Status,
        help_url: Option<&str>,
    ) -> io::Result<Outcome> {
        let payload = match self {
            Self::Unchosen | Self::Json => {
                let mut bytes = if help_url.is_some() {
                    serde_json::to_vec_pretty(&reply)?
                } else {
                    serde_json::to_vec(&reply)?
                };
                bytes.push(b'\n');
                Payload::Bytes(bytes)
            }
            Self::Markdown => {
                let mut bytes = crate::view::markdown(&serde_json::to_value(reply)?)?;
                if let Some(url) = help_url {
                    bytes.extend_from_slice(format!("\n<{url}>\n").as_bytes());
                }
                Payload::Bytes(bytes)
            }
            Self::Mcp => Payload::Value(serde_json::to_value(reply)?),
        };
        Ok(Outcome {
            payload,
            status,
            encoding: self,
            diagnostic: None,
        })
    }
    pub(crate) fn schema(self, text: &str) -> io::Result<Outcome> {
        let payload = match self {
            Self::Mcp => Payload::Value(serde_json::from_str(text)?),
            Self::Unchosen | Self::Json | Self::Markdown => {
                Payload::Bytes(text.as_bytes().to_vec())
            }
        };
        Ok(Outcome {
            payload,
            status: crate::exit::Status::Success,
            encoding: self,
            diagnostic: None,
        })
    }
}

/// Columns of the terminal on standard output, or None when it is a pipe or a file.
fn terminal_width() -> Option<usize> {
    let stdout = io::stdout();
    stdout.is_terminal().then(|| {
        #[cfg(unix)]
        let columns = rustix::termios::tcgetwinsize(&stdout).map_or(0, |size| size.ws_col);
        #[cfg(not(unix))]
        let columns = 0_u16;
        match columns {
            0 => 80,
            columns => usize::from(columns).max(40),
        }
    })
}

use warp_cli::agent::Harness;

use super::ThirdPartyHarness;
use crate::terminal::CLIAgent;

pub(crate) struct GeminiHarness;

impl ThirdPartyHarness for GeminiHarness {
    fn harness(&self) -> Harness {
        Harness::Gemini
    }

    fn cli_agent(&self) -> CLIAgent {
        CLIAgent::Gemini
    }

    fn install_docs_url(&self) -> Option<&'static str> {
        Some("https://geminicli.com/")
    }
}

#[cfg(test)]
use std::fmt::Write as _;

#[cfg(test)]
use uuid::Uuid;
use warp_cli::agent::Harness;

use super::ThirdPartyHarness;
use crate::terminal::CLIAgent;

pub(crate) struct ClaudeHarness;

impl ThirdPartyHarness for ClaudeHarness {
    fn harness(&self) -> Harness {
        Harness::Claude
    }

    fn cli_agent(&self) -> CLIAgent {
        CLIAgent::Claude
    }

    fn auth_check_command(&self) -> Option<String> {
        let cli = self.cli_agent().command_prefix();
        Some(format!("{cli} auth status --json"))
    }
}

#[cfg(test)]
fn claude_command(
    cli_name: &str,
    session_id: &Uuid,
    prompt_path: &str,
    system_prompt_path: Option<&str>,
    mcp_config_path: Option<&str>,
    resuming: bool,
) -> String {
    let flag = if resuming { "--resume" } else { "--session-id" };
    let mut cmd = format!("{cli_name} {flag} {session_id} --dangerously-skip-permissions");
    if let Some(sp_path) = system_prompt_path {
        let _ = write!(cmd, " --append-system-prompt-file '{sp_path}'");
    }
    if let Some(mcp_path) = mcp_config_path {
        let _ = write!(cmd, " --mcp-config '{mcp_path}'");
    }
    format!("{cmd} < '{prompt_path}'")
}

#[cfg(test)]
#[path = "claude_code_tests.rs"]
mod tests;

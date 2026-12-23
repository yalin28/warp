use std::fs;
use std::path::Path;

use serde_json::Value;
use tempfile::TempDir;
use uuid::Uuid;

use super::*;
use crate::ai::agent_sdk::driver::harness::claude_transcript::{
    encode_cwd, write_session_index_entry,
};

#[test]
fn claude_command_uses_session_id_when_not_resuming() {
    let uuid = Uuid::new_v4();
    let cmd = claude_command("claude", &uuid, "/tmp/prompt.txt", None, None, false);
    assert!(
        cmd.contains(&format!("--session-id {uuid}")),
        "expected --session-id flag in non-resume command, got: {cmd}"
    );
    assert!(
        !cmd.contains("--resume"),
        "non-resume command should not contain --resume, got: {cmd}"
    );
}

#[test]
fn claude_command_uses_resume_flag_when_resuming() {
    let uuid = Uuid::new_v4();
    let cmd = claude_command("claude", &uuid, "/tmp/prompt.txt", None, None, true);
    assert!(
        cmd.contains(&format!("--resume {uuid}")),
        "expected --resume flag in resume command, got: {cmd}"
    );
    assert!(
        !cmd.contains("--session-id"),
        "resume command should not contain --session-id, got: {cmd}"
    );
}

#[test]
fn claude_command_pipes_prompt_path() {
    let uuid = Uuid::new_v4();
    let cmd = claude_command(
        "claude",
        &uuid,
        "/tmp/prompt with spaces.txt",
        None,
        None,
        true,
    );
    assert!(
        cmd.contains("< '/tmp/prompt with spaces.txt'"),
        "expected single-quoted stdin redirect of the prompt path, got: {cmd}"
    );
    assert!(
        cmd.contains("--dangerously-skip-permissions"),
        "expected --dangerously-skip-permissions, got: {cmd}"
    );
}

#[test]
fn write_session_index_entry_creates_expected_entry() {
    let tmp = TempDir::new().unwrap();
    let cwd = Path::new("/my/project");
    let session_id = Uuid::new_v4();

    write_session_index_entry(session_id, cwd, tmp.path()).unwrap();

    let index_path = tmp.path().join("sessions-index.json");
    let index: Value = serde_json::from_slice(&fs::read(index_path).unwrap()).unwrap();
    let session_key = session_id.to_string();
    let entry = &index[&session_key];
    let encoded = encode_cwd(cwd);

    assert_eq!(entry["sessionId"], Value::String(session_key.clone()));
    assert_eq!(
        entry["cwd"],
        Value::String(cwd.to_string_lossy().into_owned())
    );
    assert_eq!(entry["projectPath"], Value::String(encoded.clone()));
    assert_eq!(
        entry["transcriptPath"],
        Value::String(format!("projects/{encoded}/{session_id}.jsonl"))
    );
}

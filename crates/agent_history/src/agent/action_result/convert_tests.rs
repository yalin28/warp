use super::*;

#[test]
fn read_files_partial_success_converts_failed_files() {
    let result =
        api::request::input::tool_call_result::Result::try_from(ReadFilesResult::Success {
            files: vec![FileContext::new(
                "/tmp/success.txt".to_string(),
                AnyFileContent::StringContent("hello".to_string()),
                None,
                None,
            )],
            failed_files: vec![ReadFilesFailedFile {
                path: "/tmp/missing.txt".to_string(),
                message: "File not found or could not be read".to_string(),
            }],
        })
        .expect("read_files success should convert");

    let api::request::input::tool_call_result::Result::ReadFiles(result) = result else {
        panic!("expected read_files result");
    };

    let Some(api::read_files_result::Result::AnyFilesSuccess(success)) = result.result else {
        panic!("expected any files success result");
    };

    assert_eq!(success.files.len(), 1);
    assert_eq!(success.failed_reads.len(), 1);
    assert_eq!(success.failed_reads[0].path, "/tmp/missing.txt");
    assert_eq!(
        success.failed_reads[0].message,
        "File not found or could not be read"
    );
}

#[test]
fn ask_user_question_skipped_by_auto_approve_converts_to_skipped_answers() {
    let result = api::request::input::tool_call_result::Result::from(
        AskUserQuestionResult::SkippedByAutoApprove {
            question_ids: vec!["q1".to_string(), "q2".to_string()],
        },
    );

    let api::request::input::tool_call_result::Result::AskUserQuestion(result) = result else {
        panic!("expected ask_user_question result");
    };

    let Some(api::ask_user_question_result::Result::Success(success)) = result.result else {
        panic!("expected success result");
    };

    assert_eq!(success.answers.len(), 2);
    assert_eq!(success.answers[0].question_id, "q1");
    assert_eq!(success.answers[1].question_id, "q2");
    assert!(matches!(
        success.answers[0].answer,
        Some(AskUserQuestionAnswer::Skipped(()))
    ));
    assert!(matches!(
        success.answers[1].answer,
        Some(AskUserQuestionAnswer::Skipped(()))
    ));
}

#[test]
fn mcp_history_displays_json_without_dropping_images() {
    use api::call_mcp_tool_result::success::{self, result};

    let success = api::call_mcp_tool_result::Success {
        results: vec![
            success::Result {
                result: Some(result::Result::Text(result::Text {
                    text: r#"{"ok":true}"#.into(),
                })),
            },
            success::Result {
                result: Some(result::Result::Image(result::Image {
                    mime_type: "image/png".into(),
                    data: b"YWJj".to_vec(),
                })),
            },
        ],
    };

    let restored = CallMCPToolResult::from(&success);
    let CallMCPToolResult::Success { result } = &restored else {
        panic!("expected a successful tool result");
    };
    assert_eq!(
        mcp::display_content(result),
        serde_json::json!({"ok": true})
    );
    assert_eq!(
        api::request::input::tool_call_result::Result::try_from(restored).unwrap(),
        api::request::input::tool_call_result::Result::CallMcpTool(api::CallMcpToolResult {
            result: Some(api::call_mcp_tool_result::Result::Success(success)),
        })
    );
}

#[test]
fn mcp_history_preserves_binary_resource() {
    let success = api::read_mcp_resource_result::Success {
        contents: vec![api::McpResourceContent {
            uri: "file:///archive.bin".into(),
            content_type: Some(api::mcp_resource_content::ContentType::Binary(
                api::mcp_resource_content::Binary {
                    mime_type: "application/octet-stream".into(),
                    data: b"AAEC".to_vec(),
                },
            )),
        }],
    };

    let restored = ReadMCPResourceResult::from(&success);
    assert_eq!(
        api::request::input::tool_call_result::Result::try_from(restored).unwrap(),
        api::request::input::tool_call_result::Result::ReadMcpResource(
            api::ReadMcpResourceResult {
                result: Some(api::read_mcp_resource_result::Result::Success(success)),
            }
        )
    );
}

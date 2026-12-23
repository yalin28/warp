#[cfg(not(feature = "mcp"))]
pub use api::{McpResourceContent as ResourceContent, call_mcp_tool_result::Success as ToolResult};
// Offline builds keep the original message so archived conversations round-trip without an SDK.
#[cfg(feature = "mcp")]
pub use rmcp::model::{CallToolResult as ToolResult, ResourceContents as ResourceContent};
use warp_multi_agent_api as api;

use super::{CallMCPToolResult, ReadMCPResourceResult};

impl From<&api::read_mcp_resource_result::Success> for ReadMCPResourceResult {
    fn from(success: &api::read_mcp_resource_result::Success) -> Self {
        #[cfg(not(feature = "mcp"))]
        {
            Self::Success {
                resource_contents: success.contents.clone(),
            }
        }
        #[cfg(feature = "mcp")]
        {
            let resource_contents = success
                .contents
                .iter()
                .map(|content| {
                    match &content.content_type {
                        Some(api::mcp_resource_content::ContentType::Text(text)) => {
                            rmcp::model::ResourceContents::TextResourceContents {
                                uri: content.uri.clone(),
                                mime_type: Some(text.mime_type.clone()),
                                text: text.content.clone(),
                                meta: None,
                            }
                        }
                        Some(api::mcp_resource_content::ContentType::Binary(binary)) => {
                            rmcp::model::ResourceContents::BlobResourceContents {
                                uri: content.uri.clone(),
                                mime_type: Some(binary.mime_type.clone()),
                                blob: String::from_utf8_lossy(&binary.data).into_owned(),
                                meta: None,
                            }
                        }
                        None => {
                            // Default to text if no content type is specified
                            rmcp::model::ResourceContents::TextResourceContents {
                                uri: content.uri.clone(),
                                mime_type: None,
                                text: "".to_string(),
                                meta: None,
                            }
                        }
                    }
                })
                .collect();

            ReadMCPResourceResult::Success { resource_contents }
        }
    }
}

impl From<&api::call_mcp_tool_result::Success> for CallMCPToolResult {
    fn from(success: &api::call_mcp_tool_result::Success) -> Self {
        #[cfg(not(feature = "mcp"))]
        {
            Self::Success {
                result: success.clone(),
            }
        }
        #[cfg(feature = "mcp")]
        {
            let results = success
                .results
                .iter()
                .map(|api_result| match &api_result.result {
                    Some(api::call_mcp_tool_result::success::result::Result::Text(text)) => {
                        rmcp::model::Content::text(text.text.clone())
                    }
                    Some(api::call_mcp_tool_result::success::result::Result::Image(image)) => {
                        rmcp::model::Content::image(
                            String::from_utf8_lossy(&image.data).to_string(),
                            image.mime_type.clone(),
                        )
                    }
                    Some(api::call_mcp_tool_result::success::result::Result::Resource(
                        resource,
                    )) => match &resource.content_type {
                        Some(api::mcp_resource_content::ContentType::Text(text)) => {
                            rmcp::model::Content::resource(rmcp::model::ResourceContents::text(
                                text.content.clone(),
                                resource.uri.clone(),
                            ))
                        }
                        Some(api::mcp_resource_content::ContentType::Binary(binary)) => {
                            rmcp::model::Content::resource(
                                rmcp::model::ResourceContents::BlobResourceContents {
                                    uri: resource.uri.clone(),
                                    mime_type: Some(binary.mime_type.clone()),
                                    blob: String::from_utf8_lossy(&binary.data).to_string(),
                                    meta: None,
                                },
                            )
                        }
                        None => {
                            rmcp::model::Content::resource(rmcp::model::ResourceContents::text(
                                String::new(),
                                resource.uri.clone(),
                            ))
                        }
                    },
                    None => rmcp::model::Content::text(String::new()),
                })
                .collect();

            let result = rmcp::model::CallToolResult::success(results);

            CallMCPToolResult::Success { result }
        }
    }
}

pub fn display_content(result: &ToolResult) -> serde_json::Value {
    #[cfg(feature = "mcp")]
    let text = {
        if let Some(v) = &result.structured_content {
            return v.clone();
        }
        result
            .content
            .iter()
            .filter_map(|c| {
                if let rmcp::model::RawContent::Text(t) = &c.raw {
                    Some(t.text.as_str())
                } else {
                    None
                }
            })
            .collect::<Vec<_>>()
            .join("\n")
    };
    #[cfg(not(feature = "mcp"))]
    let text = result
        .results
        .iter()
        .filter_map(|item| {
            if let Some(api::call_mcp_tool_result::success::result::Result::Text(text)) =
                &item.result
            {
                Some(text.text.as_str())
            } else {
                None
            }
        })
        .collect::<Vec<_>>()
        .join("\n");
    serde_json::from_str(&text).unwrap_or(serde_json::Value::String(text))
}

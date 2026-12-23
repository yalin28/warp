use warpui::integration::{AssertionCallback, AssertionWithDataCallback};
use warpui::{AppContext, SingletonEntity, async_assert, async_assert_eq};

use crate::ai::facts::CloudAIFactModel;
use crate::cloud_object::model::generic_string_model::GenericStringObjectId;
use crate::cloud_object::model::persistence::CloudModel;
use crate::server::ids::SyncId;

/// Assert that a specific AI fact exists with the given content
pub fn assert_rule_exists(
    expected_id_key: impl Into<String>,
    expected_content: impl Into<String>,
) -> AssertionWithDataCallback {
    let expected_id_key = expected_id_key.into();
    let expected_content = expected_content.into();
    Box::new(move |app, _window_id, data| {
        let sync_id: &SyncId = data.get(&expected_id_key).expect("No saved AI fact ID");
        CloudModel::handle(app).read(app, |cloud_model, _| {
            if let Some(ai_fact) =
                cloud_model.get_object_of_type::<GenericStringObjectId, CloudAIFactModel>(sync_id)
            {
                let content = match &ai_fact.model().string_model {
                    crate::ai::facts::AIFact::Memory(memory) => &memory.content,
                };
                async_assert_eq!(content, &expected_content, "AI fact content should match")
            } else {
                async_assert!(false, "AI fact should exist")
            }
        })
    })
}

/// Assert that the total number of AI facts matches the expected count
pub fn assert_rule_count(expected_count: usize) -> AssertionCallback {
    Box::new(move |app, _| {
        CloudModel::handle(app).read(app, |cloud_model, ctx| {
            let count = rule_count(cloud_model, ctx);
            async_assert_eq!(count, expected_count, "Rule count should match")
        })
    })
}

/// Helper function to count AI facts in the cloud model
pub fn rule_count(cloud_model: &CloudModel, _ctx: &AppContext) -> usize {
    cloud_model
        .get_all_objects_of_type::<GenericStringObjectId, CloudAIFactModel>()
        .count()
}

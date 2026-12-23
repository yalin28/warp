use super::AIExecutionProfile;

#[test]
fn legacy_profile_preserves_model_ids_without_requiring_a_model_catalog() {
    let profile: AIExecutionProfile = serde_json::from_str(
        r#"{"base_model":"custom/legacy-v1","coding_model":null,"planning_model":"retired"}"#,
    )
    .unwrap();

    assert_eq!(
        profile.base_model.as_ref().unwrap().as_str(),
        "custom/legacy-v1"
    );
    assert_eq!(profile.coding_model, None);
    let saved = serde_json::to_value(profile).unwrap();
    assert_eq!(saved["base_model"], "custom/legacy-v1");
    assert!(saved.get("planning_model").is_none());
}

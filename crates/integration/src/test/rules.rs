use warp::integration_testing::rules::{
    assert_rule_count, assert_rule_exists, create_a_personal_rule,
};
use warp::integration_testing::step::new_step_with_default_assertions;
use warp::integration_testing::terminal::wait_until_bootstrapped_single_pane_for_tab;

use super::{Builder, new_builder};

/// Test creating a rule
pub fn test_rule_creation() -> Builder {
    let key = "rule";
    let rule_content = "Never use unwrap in Rust.";
    new_builder()
        .with_step(wait_until_bootstrapped_single_pane_for_tab(0))
        .with_step(
            create_a_personal_rule(key, "Rust", rule_content).add_assertion(assert_rule_count(1)),
        )
        .with_step(
            new_step_with_default_assertions("Verify rule content")
                .add_named_assertion_with_data_from_prior_step(
                    "Check rule exists with correct content",
                    assert_rule_exists(key, rule_content),
                ),
        )
}

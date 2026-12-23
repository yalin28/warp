#[cfg(feature = "input_classifier")]
pub use ::input_classifier::{InputClassifierDecisionSource, InputType};

#[cfg(feature = "input_classifier")]
mod inner {
    use std::sync::Arc;

    use ::input_classifier::{HeuristicClassifier, InputClassifier};
    #[cfg(any(
        feature = "nld_classifier_v1",
        feature = "nld_classifier_v2",
        feature = "nld_classifier_v3"
    ))]
    use ::input_classifier::{OnnxClassifier, OnnxModel};
    use warpui::{Entity, ModelContext, SingletonEntity};

    pub struct InputClassifierModel {
        pub classifier: Arc<dyn InputClassifier>,
    }

    impl InputClassifierModel {
        pub fn new(_ctx: &mut ModelContext<Self>) -> Self {
            #[cfg(feature = "nld_classifier_v1")]
            {
                match OnnxClassifier::new(OnnxModel::BertTinyV1) {
                    Ok(classifier) => {
                        log::info!("Loaded onnx classifier bert_tiny_v1.onnx");
                        return Self {
                            classifier: Arc::new(classifier),
                        };
                    }
                    Err(e) => {
                        log::warn!("Failed to load onnx classifier bert_tiny_v1.onnx: {e:#}")
                    }
                }
            }

            #[cfg(feature = "nld_classifier_v2")]
            {
                match OnnxClassifier::new(OnnxModel::BertTinyV2) {
                    Ok(classifier) => {
                        log::info!("Loaded onnx classifier bert_tiny_v2.onnx");
                        return Self {
                            classifier: Arc::new(classifier),
                        };
                    }
                    Err(e) => {
                        log::warn!("Failed to load onnx classifier bert_tiny_v2.onnx: {e:#}")
                    }
                }
            }

            #[cfg(feature = "nld_classifier_v3")]
            {
                match OnnxClassifier::new(OnnxModel::BertTinyV3) {
                    Ok(classifier) => {
                        log::info!("Loaded onnx classifier bert_tiny_v3.onnx");
                        return Self {
                            classifier: Arc::new(classifier),
                        };
                    }
                    Err(e) => {
                        log::warn!("Failed to load onnx classifier bert_tiny_v3.onnx: {e:#}")
                    }
                }
            }

            Self {
                classifier: Arc::new(HeuristicClassifier),
            }
        }

        pub fn classifier(&self) -> Arc<dyn InputClassifier> {
            self.classifier.clone()
        }
    }

    impl Entity for InputClassifierModel {
        type Event = ();
    }

    impl SingletonEntity for InputClassifierModel {}
}

#[cfg(feature = "input_classifier")]
pub use inner::InputClassifierModel;

#[cfg(not(feature = "input_classifier"))]
mod stub {
    use std::str::FromStr;

    use serde::{Deserialize, Serialize};

    /// The type of input the user has provided.
    #[derive(Default, Debug, Copy, Clone, PartialEq, Eq, Serialize, Deserialize)]
    pub enum InputType {
        /// The user input is a shell command.
        #[default]
        Shell,
        /// The user input is a natural language query to AI.
        AI,
    }

    impl InputType {
        pub fn is_ai(&self) -> bool {
            matches!(self, InputType::AI)
        }
    }

    impl FromStr for InputType {
        type Err = String;

        fn from_str(s: &str) -> Result<Self, Self::Err> {
            match s.to_lowercase().as_str() {
                "shell" => Ok(InputType::Shell),
                "ai" => Ok(InputType::AI),
                _ => Err(format!("Invalid input type: {s}. Must be 'shell' or 'ai'")),
            }
        }
    }

    impl std::fmt::Display for InputType {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            match self {
                InputType::Shell => write!(f, "Shell"),
                InputType::AI => write!(f, "AI"),
            }
        }
    }

    /// Sources produced by the input classifier pipeline.
    #[derive(Debug, Copy, Clone, PartialEq, Eq, Serialize, Deserialize)]
    pub enum InputClassifierDecisionSource {
        InputClassifier,
        InputClassifierFallbackHeuristic,
        InputClassifierFallbackCurrentInput,
        NaturalLanguageOneOffAllowlist,
        ShellCommandAllowList,
        ShellHeuristic,
    }
}

#[cfg(not(feature = "input_classifier"))]
pub use stub::{InputClassifierDecisionSource, InputType};

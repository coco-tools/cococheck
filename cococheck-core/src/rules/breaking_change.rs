use crate::parser::{ConventionalCommit, parse_footer_line};
use crate::rules::{Rule, RuleError, code_block_lines};
use serde::{Deserialize, Serialize};

/// The tokens of the footers that mark a breaking change.
const TOKENS: [&str; 2] = ["BREAKING CHANGE", "BREAKING-CHANGE"];

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct BreakingChange {
    /// Whether the breaking change marker `!` in the header requires a `BREAKING CHANGE` footer that
    /// describes the change.
    pub footer_required: bool,
    /// Whether a `BREAKING CHANGE` footer requires the breaking change marker `!` in the header, so
    /// that breaking changes are visible in one-line logs.
    pub marker_required: bool,
    /// Whether a line that looks like a `BREAKING CHANGE` footer, but is not uppercase, is reported,
    /// because it does not mark a breaking change.
    pub uppercase_required: bool,
    /// Whether a `BREAKING CHANGE` footer in the body is reported, because it does not mark a
    /// breaking change if it is not part of the footers at the end of the message.
    pub footer_position_required: bool,
}

impl Default for BreakingChange {
    fn default() -> Self {
        BreakingChange {
            footer_required: false,
            marker_required: true,
            uppercase_required: true,
            footer_position_required: true,
        }
    }
}

impl Rule for BreakingChange {
    fn name(&self) -> &str {
        "breaking_change"
    }

    fn check(&self, commit: &ConventionalCommit) -> Vec<RuleError> {
        // A line of the footers that is a footer line starts a footer, as all other lines are
        // continuations of the values.
        let footer = commit.footer_lines.iter().find_map(|line| {
            parse_footer_line(&line.text)
                .filter(|(token, _)| token == "BREAKING CHANGE" || token == "BREAKING-CHANGE")
                .map(|(token, _)| line.span.start..line.span.start + token.len())
        });

        let mut errors = match footer {
            None if self.footer_required && commit.breaking_change_marker => {
                // The marker is right before the `: ` that separates the description.
                let marker = commit.header.len() - commit.description.len() - 3;
                vec![RuleError {
                    message: "The breaking change marker '!' requires a 'BREAKING CHANGE' footer \
                        that describes the change."
                        .to_string(),
                    span: Some(marker..marker + 1),
                }]
            }
            Some(span) if self.marker_required && !commit.breaking_change_marker => {
                vec![RuleError {
                    message:
                        "The 'BREAKING CHANGE' footer requires the breaking change marker '!' \
                        in the header."
                            .to_string(),
                    span: Some(span),
                }]
            }
            _ => vec![],
        };

        // A token with a space is only parsed as a footer if it is uppercase, so a line with wrong
        // case can be part of the body or of the value of another footer. A code block can span
        // both, if one of its paragraphs starts with a line that looks like a footer.
        let lines = || commit.body_lines.iter().chain(&commit.footer_lines);
        for (index, (line, in_code_block)) in lines().zip(code_block_lines(lines())).enumerate() {
            let Some(token) = breaking_change_token(&line.text).filter(|_| !in_code_block) else {
                continue;
            };
            let is_uppercase = TOKENS.contains(&token);
            let in_body = index < commit.body_lines.len();

            let message = if !is_uppercase && self.uppercase_required {
                format!(
                    "The footer token '{token}' must be uppercase to mark a breaking change: '{}'.",
                    token.to_uppercase()
                )
            } else if is_uppercase && in_body && self.footer_position_required {
                format!(
                    "The '{token}' footer is part of the body, so it does not mark a breaking \
                    change. It must be at the end of the message, after a blank line."
                )
            } else {
                continue;
            };

            errors.push(RuleError {
                message,
                span: Some(line.span.start..line.span.start + token.len()),
            });
        }

        errors
    }
}

/// Return the token of the `line` if it starts like a `BREAKING CHANGE` or `BREAKING-CHANGE`
/// footer, with any case of the token.
fn breaking_change_token(line: &str) -> Option<&str> {
    let (token, rest) = line.split_at_checked(TOKENS[0].len())?;
    let is_token = TOKENS.iter().any(|t| token.eq_ignore_ascii_case(t));
    let is_footer = rest.starts_with(": ") || rest.starts_with(" #");

    (is_token && is_footer).then_some(token)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::{FooterDetection, ParserConfig, parse_conventional_commit};
    use pretty_assertions::assert_eq;

    const BOTH: BreakingChange = BreakingChange {
        footer_required: true,
        marker_required: true,
        uppercase_required: true,
        footer_position_required: true,
    };

    fn check(rule: &BreakingChange, message: &str) -> Vec<RuleError> {
        let commit = parse_conventional_commit(message, &ParserConfig::default()).unwrap();
        rule.check(&commit)
    }

    #[test]
    fn requires_only_the_marker_by_default() {
        let rule = BreakingChange::default();
        assert!(check(&rule, "feat!: Remove a feature").is_empty());
        assert_eq!(
            check(
                &rule,
                "feat: Remove a feature\n\nBREAKING CHANGE: It is gone."
            )
            .len(),
            1
        );
    }

    #[test]
    fn passes_every_commit_if_both_settings_are_disabled() {
        let rule = BreakingChange {
            footer_required: false,
            marker_required: false,
            uppercase_required: false,
            footer_position_required: false,
        };
        assert!(check(&rule, "feat!: Remove a feature").is_empty());
        assert!(
            check(
                &rule,
                "feat: Remove a feature\n\nBody\nBREAKING CHANGE: It is gone."
            )
            .is_empty()
        );
        for footer in ["BREAKING CHANGE", "Breaking Change", "breaking-change"] {
            let message = format!("feat: Remove a feature\n\n{footer}: It is gone.");
            assert!(check(&rule, &message).is_empty(), "{message}");
        }
    }

    #[test]
    fn passes_consistent_commits() {
        for message in [
            "feat: Add a feature",
            "feat(api)!: Remove a feature\n\nBody.\n\nBREAKING CHANGE: It is gone.",
            "feat!: Remove a feature\n\nRefs: #1\nBREAKING-CHANGE: It is gone.",
        ] {
            assert!(check(&BOTH, message).is_empty(), "{message}");
        }
    }

    #[test]
    fn reports_a_marker_without_a_footer() {
        let message = "feat(api)!: Remove a feature\n\nBody.\n\nRefs: #1";
        let rule = BreakingChange {
            footer_required: true,
            marker_required: false,
            uppercase_required: true,
            footer_position_required: true,
        };

        let errors = check(&rule, message);

        assert_eq!(
            errors,
            vec![RuleError {
                message: "The breaking change marker '!' requires a 'BREAKING CHANGE' footer that \
                    describes the change."
                    .to_string(),
                span: Some(9..10),
            }]
        );
        assert_eq!(&message[9..10], "!");
    }

    #[test]
    fn does_not_accept_a_breaking_change_in_the_body() {
        // The footer is not separated from the body by a blank line, so it is part of the body.
        let message = "feat!: Remove a feature\n\nBody.\nBREAKING CHANGE: It is gone.";
        let rule = BreakingChange {
            footer_position_required: false,
            ..BOTH
        };

        let errors = check(&rule, message);

        assert_eq!(errors.len(), 1);
        assert_eq!(errors[0].span, Some(4..5));
    }

    #[test]
    fn reports_a_footer_in_the_body() {
        for token in ["BREAKING CHANGE", "BREAKING-CHANGE"] {
            for message in [
                // Not separated from the body by a blank line.
                format!("feat!: Remove a feature\n\nBody.\n{token}: It is gone."),
                format!("feat!: Remove a feature\n\nBody\n{token}: It is gone.\n\nRefs: #1"),
                // Followed by a paragraph that is not a footer.
                format!("feat!: Remove a feature\n\n{token}: It is gone.\n\nSee the docs."),
                format!("feat: Remove a feature\n\n{token} #1\n\nSee the docs.\n\nRefs: #1"),
            ] {
                let errors = check(&BreakingChange::default(), &message);

                assert_eq!(errors.len(), 1, "{message}");
                assert_eq!(
                    errors[0].message,
                    format!(
                        "The '{token}' footer is part of the body, so it does not mark a breaking \
                        change. It must be at the end of the message, after a blank line."
                    )
                );
                assert_eq!(&message[errors[0].span.clone().unwrap()], token);
            }
        }
    }

    #[test]
    fn reports_a_footer_before_another_footer_paragraph_with_last_paragraph_detection() {
        let message = "feat!: Remove a feature\n\nBREAKING CHANGE: It is gone.\n\nRefs: #1";
        let last_paragraph = ParserConfig {
            footer_detection: FooterDetection::LastParagraph,
        };
        let rule = BreakingChange::default();

        assert!(check(&rule, message).is_empty());

        let commit = parse_conventional_commit(message, &last_paragraph).unwrap();
        let errors = rule.check(&commit);
        assert_eq!(errors.len(), 1);
        assert_eq!(&message[errors[0].span.clone().unwrap()], "BREAKING CHANGE");
    }

    #[test]
    fn does_not_report_a_footer_in_a_code_block() {
        let message =
            "feat: Change a feature\n\nThe output is:\n```\nBREAKING CHANGE: It is gone.\n```";
        assert!(check(&BreakingChange::default(), message).is_empty());
    }

    #[test]
    fn reports_a_footer_without_a_marker() {
        let message = "feat: Remove a feature\n\nRefs: #1\nBREAKING-CHANGE: It is\ngone.";
        let rule = BreakingChange::default();

        let errors = check(&rule, message);

        assert_eq!(
            errors,
            vec![RuleError {
                message: "The 'BREAKING CHANGE' footer requires the breaking change marker '!' in \
                    the header."
                    .to_string(),
                span: Some(33..48),
            }]
        );
        assert_eq!(&message[33..48], "BREAKING-CHANGE");
    }

    #[test]
    fn reports_tokens_that_are_not_uppercase() {
        for (token, uppercase) in [
            ("Breaking Change", "BREAKING CHANGE"),
            ("breaking change", "BREAKING CHANGE"),
            ("Breaking-Change", "BREAKING-CHANGE"),
            ("breaking-change", "BREAKING-CHANGE"),
            ("BREAKING Change", "BREAKING CHANGE"),
        ] {
            for message in [
                // In the last paragraph, which is parsed as body if the token has a space.
                format!("feat!: Remove a feature\n\nBody.\n\n{token}: It is gone."),
                // Before another footer paragraph.
                format!("feat!: Remove a feature\n\n{token}: It is gone.\n\nRefs: #1"),
                // After another footer, where it is parsed as its value if the token has a space.
                format!("feat!: Remove a feature\n\nRefs: #1\n{token}: It is gone."),
                // Not separated from the body by a blank line.
                format!("feat!: Remove a feature\n\nBody.\n{token}: It is gone."),
                format!("feat!: Remove a feature\n\n{token} #1"),
            ] {
                let errors = check(&BreakingChange::default(), &message);

                assert_eq!(errors.len(), 1, "{message}");
                assert_eq!(
                    errors[0].message,
                    format!(
                        "The footer token '{token}' must be uppercase to mark a breaking change: \
                        '{uppercase}'."
                    )
                );
                assert_eq!(&message[errors[0].span.clone().unwrap()], token);
            }
        }
    }

    #[test]
    fn reports_every_token_that_is_not_uppercase() {
        let message = "feat: Remove a feature\n\nBreaking change: One.\n\nbreaking-change: Two.";
        assert_eq!(check(&BreakingChange::default(), message).len(), 2);
    }

    #[test]
    fn does_not_report_prose_about_breaking_changes() {
        for body in [
            "Breaking changes: None.",
            "Breaking change of the API.",
            "Breaking change:",
            "This is a breaking change: It is gone.",
            "Non-breaking change: It is still there.",
            "Bréaking change: It is gone.",
            "The output is:\n```\nBreaking change: It is gone.\n```",
            "The output is:\n~~~\nfirst\n\nbreaking-change: It is gone.\n~~~\n\nRefs: #1",
        ] {
            let message = format!("feat: Change a feature\n\n{body}");
            assert!(
                check(&BreakingChange::default(), &message).is_empty(),
                "{message}"
            );
        }
    }
}

use crate::parser::{ConventionalCommit, parse_footer_line};
use crate::rules::{Rule, RuleError, code_block_lines};
use serde::{Deserialize, Serialize};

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
}

impl Default for BreakingChange {
    fn default() -> Self {
        BreakingChange {
            footer_required: false,
            marker_required: true,
            uppercase_required: true,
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

        if self.uppercase_required {
            // A token with a space is only parsed as a footer if it is uppercase, so a line with
            // wrong case can be part of the body or of the value of another footer. A code block
            // can span both, if one of its paragraphs starts with a line that looks like a footer.
            let lines = || commit.body_lines.iter().chain(&commit.footer_lines);
            let lines = lines()
                .zip(code_block_lines(lines()))
                .filter_map(|(line, in_code_block)| (!in_code_block).then_some(line));
            errors.extend(lines.filter_map(|line| {
                let token = wrong_case_token(&line.text)?;
                Some(RuleError {
                    message: format!(
                        "The footer token '{token}' must be uppercase to mark a breaking change: \
                        '{}'.",
                        token.to_uppercase()
                    ),
                    span: Some(line.span.start..line.span.start + token.len()),
                })
            }));
        }

        errors
    }
}

/// Return the token of the `line` if it starts like a `BREAKING CHANGE` or `BREAKING-CHANGE`
/// footer, but the token is not uppercase.
fn wrong_case_token(line: &str) -> Option<&str> {
    const TOKENS: [&str; 2] = ["BREAKING CHANGE", "BREAKING-CHANGE"];

    let (token, rest) = line.split_at_checked(TOKENS[0].len())?;
    let is_token = TOKENS.iter().any(|t| token.eq_ignore_ascii_case(t));
    let is_footer = rest.starts_with(": ") || rest.starts_with(" #");

    (is_token && is_footer && !TOKENS.contains(&token)).then_some(token)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::{ParserConfig, parse_conventional_commit};
    use pretty_assertions::assert_eq;

    const BOTH: BreakingChange = BreakingChange {
        footer_required: true,
        marker_required: true,
        uppercase_required: true,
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
        };
        assert!(check(&rule, "feat!: Remove a feature").is_empty());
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
        assert_eq!(check(&BOTH, message).len(), 1);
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

# Message structure

CoCoCheck checks a commit message in two steps. First, the parser splits the message into the
header, the body, and the footers, as defined by the
[Conventional Commits](https://www.conventionalcommits.org/) specification. Then, the
[rules](rules.md) check these parts. A message that cannot be split fails with a
[parse error](#parse-errors), and no rules are applied to it.

In the following message, the first line is the header. It consists of the type `feat`, the scope
`cli`, the `!` that marks a breaking change, and the description. The paragraph after the header is
the body, and the last two paragraphs contain three footers:

```text
feat(cli)!: Add an option to select the output format

The report can now also be printed as JSON, so that other tools can
process it.

BREAKING CHANGE: The --json option was removed. Use --format json
instead.

Refs: #123
Signed-off-by: Jane Doe <jane@example.org>
```

## Parse errors

The parser only checks what it needs to find the parts of a message: the form of the
[header](#header), and the [blank line after it](#blank-line-after-the-header). A message that fails
one of these checks is reported with a parse error, which marks the problem in the message:

```text
Commit 1/1 b911299 "Update stuff." failed to parse:

error: invalid header: expected ': ' after the type
  |
1 | Update stuff.
  |       ^
```

Unlike the violation of a rule, a parse error cannot be configured:

- It always fails the commit. The checks of the parser cannot be disabled, and they cannot be
  reported as warnings.
- The [`ignores` and `ignore_authors` settings of a rule](rules.md#ignoring-commits-for-a-rule) only
  skip that rule, so they do not prevent a parse error.

To accept a message that cannot be parsed, [ignore the commit](configuration.md#ignored-commits)
with the global `ignores` or `ignore_authors` setting. Ignored commits are not parsed. By default,
CoCoCheck ignores the messages created by Git, like `Merge branch 'main'`.

## Header

The header is the first line of the message. It must have the form `type(scope)!: description`,
where the scope and the `!` are optional:

- The type consists of letters, digits, and underscores.
- The scope directly follows the type and is enclosed in parentheses. It can contain any character
  except `)`, so it can also name multiple scopes, like `feat(cli, core): Add a feature`.
- The `!` is the last character before the colon.
- The description follows the colon and a space, and must not be empty.

For example, the following headers are valid:

```text
feat: Add a feature
fix(parser): Handle empty lines
refactor!: Remove the deprecated options
feat(cli)!: Rename the format option
```

A header that does not have this form is rejected with one of the following errors, which all start
with `invalid header:`:

| Header                      | Error                                                                          |
|-----------------------------|--------------------------------------------------------------------------------|
| `: Add a feature`           | `the header must start with a type`                                            |
| `feat-ui: Add a feature`    | `the type must only contain letters, digits and underscores, but contains '-'` |
| `feat(cli: Add a feature`   | `the scope is missing a closing parenthesis`                                   |
| `feat(): Add a feature`     | `the scope must not be empty`                                                  |
| `Add a feature`             | `expected ': ' after the type`                                                 |
| `feat(cli) Add a feature`   | `expected ': ' after the scope`                                                |
| `feat!(cli): Add a feature` | `expected ': ' after '!'`                                                      |
| `feat : Add a feature`      | `unexpected whitespace before ':'`                                             |
| `feat:Add a feature`        | `expected a space after ':'`                                                   |
| `feat:`                     | `the description must not be empty`                                            |

A header that starts with whitespace is rejected with `the header must not start with whitespace`,
and an empty message with `the header is empty`.

A header without a type, like `Add a feature`, is reported as `expected ': ' after the type`,
because its first word is read as the type.

## Blank line after the header

If the message has more than one line, the second line must be blank. The following message is
rejected, because the body directly follows the header:

```text
feat: Add a feature
This is the body.
```

```text
Commit 1/1 9be2a53 "feat: Add a feature" failed to parse:

error: the line after the header must be empty
  |
2 | This is the body.
  | ^^^^^^^^^^^^^^^^^
```

A footer must be separated from the header by a blank line as well.

## Body and footers

The lines after the header are split into paragraphs, which are separated by one or more blank
lines. The paragraphs at the end of the message whose first line is a footer line contain the
footers, and all paragraphs before them are the body. Both are optional.

A footer line consists of a token, followed by `: ` or ` #`, and a value, for example
`Refs: #123`, `Fixes #42`, or `BREAKING CHANGE: The API has changed`. A token consists of letters,
digits, and hyphens, like `Signed-off-by`, and `BREAKING CHANGE` is the only token with a space. A
token in brackets, like a link reference `[1]: https://example.org`, must be followed by `: `, so
that a numbered list like `[1] #123` is not taken for footers.

A line of a footer paragraph that is not a footer line continues the value of the footer before it.
In the message at the top of this page, the line `instead.` belongs to the `BREAKING CHANGE` footer.

To only detect footers in the last paragraph of the message, like Git does for trailers, change the
[`footer_detection`](configuration.md#parser) setting.

The parser does not reject a message because of its body or its footers. A line that is not a
footer line is part of the body, or continues a footer. A misplaced footer is therefore parsed as
body, like `Refs: #123` in the following message, which is the second line of a body paragraph:

```text
feat: Add a feature

This is the body.
Refs: #123
```

Misplaced footers are reported by rules:
[`blank_line_before_footer`](rules.md#blank_line_before_footer) reports footer lines at the end of a
body paragraph, and [`breaking_change`](rules.md#breaking_change) reports `BREAKING CHANGE` footers
in the body.

## Checks left to the rules

The parser accepts every message that it can split, even if the message does not follow the
specification in other ways. The following messages are parsed, and only fail if a rule reports
them:

| Message                                                  | Checked by                                                                       |
|----------------------------------------------------------|----------------------------------------------------------------------------------|
| An uppercase type, like `FEAT: Add a feature`.           | [`type_case`](rules.md#type_case)                                                |
| An unknown type, like `feature: Add a feature`.          | [`allowed_types`](rules.md#allowed_types)                                        |
| Any text as scope, like `feat(My Scope): Add a feature`. | [`scope_case`](rules.md#scope_case), [`allowed_scopes`](rules.md#allowed_scopes) |
| Whitespace at the end of a line.                         | [`no_trailing_whitespace`](rules.md#no_trailing_whitespace)                      |
| A footer that is not separated from the body.            | [`blank_line_before_footer`](rules.md#blank_line_before_footer)                  |
| A `BREAKING CHANGE` footer without a `!` in the header.  | [`breaking_change`](rules.md#breaking_change)                                    |

See [Rules](rules.md) for all rules and their settings.

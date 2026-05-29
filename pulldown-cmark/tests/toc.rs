use pulldown_cmark::{Event, Options, Parser, ShortcodeKind};

/// Helper to collect events from markdown input.
fn parse_events(input: &str) -> Vec<Event<'_>> {
    Parser::new_ext(input, Options::empty()).collect()
}

/// Helper to render markdown to HTML.
#[cfg(feature = "html")]
fn render_html(input: &str) -> String {
    let parser = Parser::new_ext(input, Options::empty());
    let mut html_output = String::new();
    pulldown_cmark::html::push_html(&mut html_output, parser);
    html_output
}

fn has_event(events: &[Event<'_>], expected: &Event<'_>) -> bool {
    events.iter().any(|e| e == expected)
}

fn count_event(events: &[Event<'_>], expected: &Event<'_>) -> usize {
    events.iter().filter(|e| *e == expected).count()
}

const TOC: Event<'static> = Event::Shortcode(ShortcodeKind::TableOfContents);
const TOSP: Event<'static> = Event::Shortcode(ShortcodeKind::TableOfSubpages);

// ═══════════════════════════════════════════════════════════════════════
//  [[_TOC_]] tests
// ═══════════════════════════════════════════════════════════════════════

#[test]
fn toc_standalone_line() {
    let events = parse_events("[[_TOC_]]\n");
    assert!(has_event(&events, &TOC), "{events:?}");
}

#[test]
fn toc_standalone_no_trailing_newline() {
    let events = parse_events("[[_TOC_]]");
    assert!(has_event(&events, &TOC), "{events:?}");
}

#[test]
fn toc_must_be_uppercase() {
    // Azure DevOps requires the literal uppercase form; lowercase / mixed
    // case must NOT be recognised.
    for input in &["[[_toc_]]\n", "[[_Toc_]]\n", "[[_tOc_]]\n"] {
        let events = parse_events(input);
        assert!(
            !has_event(&events, &TOC),
            "input={input:?} events={events:?}"
        );
    }
}

#[test]
fn toc_with_trailing_whitespace() {
    let events = parse_events("[[_TOC_]]   \n");
    assert!(has_event(&events, &TOC), "{events:?}");
}

#[test]
fn toc_with_trailing_tab() {
    let events = parse_events("[[_TOC_]]\t\n");
    assert!(has_event(&events, &TOC), "{events:?}");
}

#[test]
fn toc_with_text_before() {
    let events = parse_events("hello [[_TOC_]]\n");
    assert!(!has_event(&events, &TOC), "{events:?}");
}

#[test]
fn toc_with_text_after() {
    let events = parse_events("[[_TOC_]] hello\n");
    assert!(!has_event(&events, &TOC), "{events:?}");
}

#[test]
fn toc_inline_in_paragraph() {
    let events = parse_events("Some text [[_TOC_]] more text\n");
    assert!(!has_event(&events, &TOC), "{events:?}");
}

#[test]
fn toc_inside_code_fence() {
    let events = parse_events("```\n[[_TOC_]]\n```\n");
    assert!(!has_event(&events, &TOC), "{events:?}");
}

#[test]
fn toc_inside_indented_code_block() {
    let events = parse_events("    [[_TOC_]]\n");
    assert!(!has_event(&events, &TOC), "{events:?}");
}

#[test]
fn toc_inside_inline_code() {
    let events = parse_events("`[[_TOC_]]`\n");
    assert!(!has_event(&events, &TOC), "{events:?}");
}

#[test]
fn toc_does_not_interrupt_paragraph() {
    // The marker only counts as a shortcode when it stands alone in its own
    // block. A line immediately following paragraph text becomes part of
    // the paragraph (soft break + literal text), it must NOT split the
    // paragraph or emit a shortcode event.
    let events = parse_events("foo\n[[_TOC_]]\nbar\n");
    assert!(!has_event(&events, &TOC), "{events:?}");
}

#[test]
fn toc_after_blank_line_is_block() {
    // After a blank line the parser is at a fresh block position, so the
    // marker IS recognised.
    let events = parse_events("foo\n\n[[_TOC_]]\n");
    assert!(has_event(&events, &TOC), "{events:?}");
}

#[cfg(feature = "html")]
#[test]
fn toc_produces_no_html() {
    assert_eq!(render_html("[[_TOC_]]\n"), "");
}

#[cfg(feature = "html")]
#[test]
fn toc_no_html_with_surrounding_content() {
    let html = render_html("# Heading\n\n[[_TOC_]]\n\nSome text\n");
    assert!(!html.contains("TOC"), "{html:?}");
    assert!(html.contains("<h1>Heading</h1>"), "{html:?}");
    assert!(html.contains("<p>Some text</p>"), "{html:?}");
}

#[test]
fn toc_multiple_occurrences() {
    let events = parse_events("[[_TOC_]]\n\nSome text\n\n[[_TOC_]]\n");
    assert_eq!(count_event(&events, &TOC), 2);
}

#[test]
fn toc_with_crlf_line_endings() {
    let events = parse_events("[[_TOC_]]\r\n");
    assert!(has_event(&events, &TOC), "{events:?}");
}

// ═══════════════════════════════════════════════════════════════════════
//  [[_TOSP_]] tests
// ═══════════════════════════════════════════════════════════════════════

#[test]
fn tosp_standalone_line() {
    let events = parse_events("[[_TOSP_]]\n");
    assert!(has_event(&events, &TOSP), "{events:?}");
}

#[test]
fn tosp_standalone_no_trailing_newline() {
    let events = parse_events("[[_TOSP_]]");
    assert!(has_event(&events, &TOSP), "{events:?}");
}

#[test]
fn tosp_must_be_uppercase() {
    for input in &["[[_tosp_]]\n", "[[_Tosp_]]\n", "[[_tOsP_]]\n"] {
        let events = parse_events(input);
        assert!(
            !has_event(&events, &TOSP),
            "input={input:?} events={events:?}"
        );
    }
}

#[test]
fn tosp_with_trailing_whitespace() {
    let events = parse_events("[[_TOSP_]]   \n");
    assert!(has_event(&events, &TOSP), "{events:?}");
}

#[test]
fn tosp_with_text_before() {
    let events = parse_events("hello [[_TOSP_]]\n");
    assert!(!has_event(&events, &TOSP), "{events:?}");
}

#[test]
fn tosp_with_text_after() {
    let events = parse_events("[[_TOSP_]] hello\n");
    assert!(!has_event(&events, &TOSP), "{events:?}");
}

#[test]
fn tosp_inline_in_paragraph() {
    let events = parse_events("Some text [[_TOSP_]] more text\n");
    assert!(!has_event(&events, &TOSP), "{events:?}");
}

#[test]
fn tosp_inside_code_fence() {
    let events = parse_events("```\n[[_TOSP_]]\n```\n");
    assert!(!has_event(&events, &TOSP), "{events:?}");
}

#[test]
fn tosp_inside_indented_code_block() {
    let events = parse_events("    [[_TOSP_]]\n");
    assert!(!has_event(&events, &TOSP), "{events:?}");
}

#[test]
fn tosp_inside_inline_code() {
    let events = parse_events("`[[_TOSP_]]`\n");
    assert!(!has_event(&events, &TOSP), "{events:?}");
}

#[test]
fn tosp_does_not_interrupt_paragraph() {
    let events = parse_events("foo\n[[_TOSP_]]\nbar\n");
    assert!(!has_event(&events, &TOSP), "{events:?}");
}

#[cfg(feature = "html")]
#[test]
fn tosp_produces_no_html() {
    assert_eq!(render_html("[[_TOSP_]]\n"), "");
}

#[cfg(feature = "html")]
#[test]
fn tosp_no_html_with_surrounding_content() {
    let html = render_html("# Heading\n\n[[_TOSP_]]\n\nSome text\n");
    assert!(!html.contains("TOSP"), "{html:?}");
    assert!(html.contains("<h1>Heading</h1>"), "{html:?}");
    assert!(html.contains("<p>Some text</p>"), "{html:?}");
}

#[test]
fn tosp_between_paragraphs() {
    let events = parse_events("Para 1\n\n[[_TOSP_]]\n\nPara 2\n");
    assert_eq!(count_event(&events, &TOSP), 1);
}

#[test]
fn tosp_multiple_occurrences() {
    let events = parse_events("[[_TOSP_]]\n\nSome text\n\n[[_TOSP_]]\n");
    assert_eq!(count_event(&events, &TOSP), 2);
}

#[test]
fn tosp_with_crlf_line_endings() {
    let events = parse_events("[[_TOSP_]]\r\n");
    assert!(has_event(&events, &TOSP), "{events:?}");
}

// ═══════════════════════════════════════════════════════════════════════
//  Mixed shortcode tests
// ═══════════════════════════════════════════════════════════════════════

#[test]
fn mixed_toc_and_tosp() {
    let events = parse_events("[[_TOC_]]\n\n[[_TOSP_]]\n");
    assert_eq!(count_event(&events, &TOC), 1);
    assert_eq!(count_event(&events, &TOSP), 1);
}

#[test]
fn mixed_toc_and_tosp_with_content() {
    let events = parse_events("# Title\n\n[[_TOC_]]\n\nSome text\n\n[[_TOSP_]]\n\nMore text\n");
    assert_eq!(count_event(&events, &TOC), 1);
    assert_eq!(count_event(&events, &TOSP), 1);
}

#[cfg(feature = "html")]
#[test]
fn mixed_produces_no_html() {
    let html = render_html("[[_TOC_]]\n\n[[_TOSP_]]\n");
    assert_eq!(html, "");
}

#[test]
fn toc_and_tosp_do_not_interfere() {
    // Ensure TOC marker does not emit TOSP and vice versa
    let toc_events = parse_events("[[_TOC_]]\n");
    assert!(!has_event(&toc_events, &TOSP));

    let tosp_events = parse_events("[[_TOSP_]]\n");
    assert!(!has_event(&tosp_events, &TOC));
}

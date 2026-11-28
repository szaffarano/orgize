use nom::{
    bytes::complete::take_while,
    combinator::{map, opt},
    IResult, Input as _,
};

use super::{
    combinator::{
        l_bracket2_token, l_bracket_token, node, r_bracket2_token, r_bracket_token, GreenElement,
    },
    input::Input,
    object::link_description_object_nodes,
    SyntaxKind::*,
};

#[cfg_attr(
    feature = "tracing",
    tracing::instrument(level = "debug", skip(input), fields(input = input.s))
)]
pub fn link_node(input: Input) -> IResult<Input, GreenElement, ()> {
    let mut parser = map(
        (
            l_bracket2_token,
            take_while(|c: char| c != '<' && c != '>' && c != ']'),
            opt((
                r_bracket_token,
                l_bracket_token,
                take_while(|c: char| c != '[' && c != ']'),
            )),
            r_bracket2_token,
        ),
        |(l_bracket2, path, desc, r_bracket2)| {
            let mut children = vec![l_bracket2, path.token(LINK_PATH)];

            if let Some((r_bracket, l_bracket, desc)) = desc {
                children.extend([r_bracket, l_bracket]);
                children.extend(link_description_object_nodes(desc));
            }

            children.push(r_bracket2);

            node(LINK, children)
        },
    );
    crate::lossless_parser!(parser, input)
}

/// Returns the length of the link type at the start of `s`, if `s` starts
/// with one of `types` followed by a colon. The colon is not included.
///
/// Types are compared case-insensitively, like Org does.
pub fn link_type_len(s: &str, types: &[String]) -> Option<usize> {
    types
        .iter()
        .map(String::as_str)
        .filter(|t| !t.is_empty())
        .find(|t| {
            s.get(..t.len()).is_some_and(|p| p.eq_ignore_ascii_case(t))
                && s.as_bytes().get(t.len()) == Some(&b':')
        })
        .map(str::len)
}

/// Returns `true` if `c` is a word constituent in Org's syntax table
///
/// Plain links must start at the beginning of a word.
pub fn is_word_char(c: char) -> bool {
    c.is_alphanumeric() || matches!(c, '\'' | '%' | '$')
}

/// Characters a plain link path may contain outside of parentheses
fn is_plain_path_char(c: char) -> bool {
    !matches!(c, '[' | ']' | '(' | ')' | '<' | '>' | ' ' | '\t' | '\n')
}

/// Characters a plain link path may end with, besides a parenthesized group
fn is_plain_path_end(c: char) -> bool {
    if c == '-' || c == '/' {
        true
    } else if c.is_ascii() {
        !c.is_ascii_punctuation() && !c.is_ascii_whitespace()
    } else {
        c.is_alphanumeric()
    }
}

/// Matches a parenthesized group at the start of `s`, e.g. `(foo)` or
/// `[a(b)c]`, nested at most two levels deep, and returns its length.
fn plain_path_group(s: &str) -> Option<usize> {
    let is_open = |c: char| matches!(c, '(' | '[' | '<');
    let is_close = |c: char| matches!(c, ')' | ']' | '>');

    let mut chars = s.char_indices();
    if !chars.next().is_some_and(|(_, c)| is_open(c)) {
        return None;
    }
    let mut inner = false;
    for (i, c) in chars {
        if is_plain_path_char(c) {
            continue;
        }
        if inner {
            if !is_close(c) {
                return None;
            }
            inner = false;
        } else if is_open(c) {
            inner = true;
        } else if is_close(c) {
            return Some(i + c.len_utf8());
        } else {
            return None;
        }
    }
    None
}

/// Returns the length of the path of a plain link
///
/// The path is a run of non-blank characters and parenthesized groups, at
/// least two of them, and must end with a letter, a digit, `-`, `/` or a
/// parenthesized group.
fn plain_path_len(s: &str) -> Option<usize> {
    let (mut pos, mut units, mut end) = (0, 0, None);
    while let Some(c) = s[pos..].chars().next() {
        let (len, can_end) = if is_plain_path_char(c) {
            (c.len_utf8(), is_plain_path_end(c))
        } else if let Some(len) = plain_path_group(&s[pos..]) {
            (len, true)
        } else {
            break;
        };
        pos += len;
        units += 1;
        if can_end && units >= 2 {
            end = Some(pos);
        }
    }
    end
}

/// Parses a plain link, e.g. `https://orgmode.org`
///
/// The caller must make sure the link starts at the beginning of a word.
#[cfg_attr(
    feature = "tracing",
    tracing::instrument(level = "debug", skip(input), fields(input = input.s))
)]
pub fn plain_link_node(input: Input) -> IResult<Input, GreenElement, ()> {
    let type_len = link_type_len(input.s, &input.c.link_types).ok_or(nom::Err::Error(()))?;
    let path_len = plain_path_len(&input.s[type_len + 1..]).ok_or(nom::Err::Error(()))?;
    let (rest, link) = input.take_split(type_len + 1 + path_len);
    Ok((rest, node(LINK, [link.token(LINK_PATH)])))
}

/// Parses an angle link, e.g. `<https://orgmode.org>`
///
/// Unlike plain links, the path may contain spaces and continue on the
/// following lines, as long as they are not blank.
#[cfg_attr(
    feature = "tracing",
    tracing::instrument(level = "debug", skip(input), fields(input = input.s))
)]
pub fn angle_link_node(input: Input) -> IResult<Input, GreenElement, ()> {
    let err = || nom::Err::Error(());
    let s = input.s.strip_prefix('<').ok_or_else(err)?;
    let type_len = link_type_len(s, &input.c.link_types).ok_or_else(err)?;

    let mut pos = type_len + 1;
    loop {
        pos += s[pos..].find(['>', '\n']).ok_or_else(err)?;
        if s.as_bytes()[pos] == b'>' {
            break;
        }
        // the path continues on the next line, which must not be blank
        // and must not start with `>`
        pos += 1;
        pos += s[pos..].len() - s[pos..].trim_start_matches([' ', '\t']).len();
        if matches!(s.as_bytes().get(pos), None | Some(b'>' | b'\n')) {
            return Err(err());
        }
    }

    let (rest, link) = input.take_split(pos + 2);
    Ok((
        rest,
        node(
            LINK,
            [
                link.slice(..1).token(L_ANGLE),
                link.slice(1..pos + 1).token(LINK_PATH),
                link.slice(pos + 1..).token(R_ANGLE),
            ],
        ),
    ))
}

#[test]
fn parse() {
    use crate::{ast::Link, tests::to_ast, ParseConfig};

    let to_link = to_ast::<Link>(link_node);

    let link = to_link("[[#id]]");
    insta::assert_debug_snapshot!(
        link.syntax,
        @r###"
    LINK@0..7
      L_BRACKET2@0..2 "[["
      LINK_PATH@2..5 "#id"
      R_BRACKET2@5..7 "]]"
    "###
    );

    let link = to_link("[[#id][desc]]");
    insta::assert_debug_snapshot!(
        link.syntax,
        @r###"
    LINK@0..13
      L_BRACKET2@0..2 "[["
      LINK_PATH@2..5 "#id"
      R_BRACKET@5..6 "]"
      L_BRACKET@6..7 "["
      TEXT@7..11 "desc"
      R_BRACKET2@11..13 "]]"
    "###
    );

    let link = to_link("[[file:/home/dominik/images/jupiter.jpg]]");
    insta::assert_debug_snapshot!(
        link.syntax,
        @r###"
    LINK@0..41
      L_BRACKET2@0..2 "[["
      LINK_PATH@2..39 "file:/home/dominik/im ..."
      R_BRACKET2@39..41 "]]"
    "###
    );

    let link = to_link("[[https://orgmode.org][*bold* description]]");
    insta::assert_debug_snapshot!(
        link.syntax,
        @r###"
    LINK@0..43
      L_BRACKET2@0..2 "[["
      LINK_PATH@2..21 "https://orgmode.org"
      R_BRACKET@21..22 "]"
      L_BRACKET@22..23 "["
      BOLD@23..29
        STAR@23..24 "*"
        TEXT@24..28 "bold"
        STAR@28..29 "*"
      TEXT@29..41 " description"
      R_BRACKET2@41..43 "]]"
    "###
    );

    let config = &ParseConfig::default();

    assert!(link_node(("[[#id][desc]", config).into()).is_err());
}

#[test]
fn parse_multiline_link() {
    use crate::{ast::Link, tests::to_ast, Org};
    use rowan::ast::AstNode;

    let to_link = to_ast::<Link>(link_node);

    let link = to_link("[[really long link\nthat keeps going]]");
    assert_eq!(link.syntax.text(), "[[really long link\nthat keeps going]]");

    let link = to_link("[[https://example.com][some\ndescription]]");
    assert_eq!(
        link.syntax.text(),
        "[[https://example.com][some\ndescription]]"
    );

    let org = Org::parse("a [[really long link\nthat keeps going]] b\n");
    assert_eq!(
        org.document()
            .syntax()
            .descendants()
            .filter_map(Link::cast)
            .count(),
        1
    );
}

#[test]
fn parse_plain_link() {
    use crate::{ast::Link, tests::to_ast, ParseConfig};

    let to_link = to_ast::<Link>(plain_link_node);

    let link = to_link("https://orgmode.org");
    insta::assert_debug_snapshot!(
        link.syntax,
        @r###"
    LINK@0..19
      LINK_PATH@0..19 "https://orgmode.org"
    "###
    );

    let config = &ParseConfig::default();
    let path = |s: &str| {
        plain_link_node((s, config).into())
            .ok()
            .map(|(_, n)| n.to_string())
    };

    // trailing punctuation is not part of the link, except `-` and `/`
    assert_eq!(path("https://a.b.").as_deref(), Some("https://a.b"));
    assert_eq!(path("https://a.b/c:").as_deref(), Some("https://a.b/c"));
    assert_eq!(path("https://a.b/c-").as_deref(), Some("https://a.b/c-"));
    assert_eq!(path("https://a.b//").as_deref(), Some("https://a.b//"));
    assert_eq!(path("mailto:a@b.c,").as_deref(), Some("mailto:a@b.c"));
    // parentheses must be balanced, at most two levels deep
    assert_eq!(path("https://a/(b)!").as_deref(), Some("https://a/(b)"));
    assert_eq!(
        path("https://a/b(c(d)e)").as_deref(),
        Some("https://a/b(c(d)e)")
    );
    assert_eq!(path("https://a/((b))").as_deref(), Some("https://a/((b))"));
    assert_eq!(path("https://a/(((b)))").as_deref(), Some("https://a/"));
    assert_eq!(path("https://a/b)").as_deref(), Some("https://a/b"));
    assert_eq!(path("https://a/(b c)").as_deref(), Some("https://a/"));
    assert_eq!(path("https://a/<b>").as_deref(), Some("https://a/<b>"));
    // non-ASCII letters may end a link, other symbols may not
    assert_eq!(path("https://a/é").as_deref(), Some("https://a/é"));
    assert_eq!(path("https://a/b€").as_deref(), Some("https://a/b"));
    // types are case-insensitive
    assert_eq!(path("HTTPS://a.b").as_deref(), Some("HTTPS://a.b"));
    assert_eq!(path("file+sys:/a").as_deref(), Some("file+sys:/a"));
    // the path needs at least two characters
    assert_eq!(path("https:a"), None);
    assert_eq!(path("https:ab").as_deref(), Some("https:ab"));
    assert_eq!(path("https: a"), None);
    assert_eq!(path("unknown://a.b"), None);
}

#[test]
fn parse_angle_link() {
    use crate::{ast::Link, tests::to_ast, ParseConfig};

    let to_link = to_ast::<Link>(angle_link_node);

    let link = to_link("<https://orgmode\n  .org>");
    insta::assert_debug_snapshot!(
        link.syntax,
        @r###"
    LINK@0..24
      L_ANGLE@0..1 "<"
      LINK_PATH@1..23 "https://orgmode\n  .org"
      R_ANGLE@23..24 ">"
    "###
    );

    let config = &ParseConfig::default();
    let link = |s: &str| {
        angle_link_node((s, config).into())
            .ok()
            .map(|(_, n)| n.to_string())
    };

    assert_eq!(link("<mailto:a b>").as_deref(), Some("<mailto:a b>"));
    assert_eq!(link("<https:>").as_deref(), Some("<https:>"));
    assert_eq!(link("<https://a\n>"), None);
    assert_eq!(link("<https://a\n\nb>"), None);
    assert_eq!(link("<https://a"), None);
    assert_eq!(link("<unknown:a>"), None);
}

#[test]
fn plain_links_in_objects() {
    use crate::{ast::Link, Org};
    use rowan::ast::AstNode;

    let links = |s: &str| {
        Org::parse(s)
            .document()
            .syntax()
            .descendants()
            .filter_map(Link::cast)
            .map(|l| l.path().to_string())
            .collect::<Vec<_>>()
    };

    assert_eq!(
        links("A link: https://orgmode.org."),
        ["https://orgmode.org"]
    );
    assert_eq!(
        links("<https://a.b> <<c>> <2024-01-01 Mon>"),
        ["https://a.b"]
    );
    assert_eq!(links("https://a_b.c^d"), ["https://a_b.c^d"]);
    assert_eq!(
        links("*https://a.b* (mailto:c@d.e)"),
        ["https://a.b", "mailto:c@d.e"]
    );
    // plain links must start at the beginning of a word
    assert!(links("xhttps://a.b 'https://a.b' éhttps://a.b").is_empty());
    assert_eq!(links("-https://a.b"), ["https://a.b"]);
    assert_eq!(links("=a=https://b.c"), ["https://b.c"]);
    // no plain links in verbatim text or link descriptions
    assert!(links("=https://a.b= ~https://a.b~").is_empty());
    assert_eq!(links("[[x][https://a.b]]"), ["x"]);
    // a radio target only contains minimal objects
    assert!(links("<<<https://a.b>>>").is_empty());
    assert_eq!(links("| https://a.b |"), ["https://a.b"]);
    assert_eq!(links("* see https://a.b"), ["https://a.b"]);
}

#[test]
fn plain_link_round_trip() {
    use crate::Org;

    for s in [
        "see https://a.b. or <https://c\n d>, ok",
        "ééhttps://a é https://a€ <https://a\n> https:a",
        "* https://a :tag:\n- https://b :: c\n| https://d |",
    ] {
        assert_eq!(Org::parse(s).to_org(), s);
    }
}

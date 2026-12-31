// Copyright (C) 2026 Koimsurai
// SPDX-License-Identifier: AGPL-3.0-only
// Additional terms under section 7 of the license: see NOTICE.
// Modified version by bukai666, 2026-12-31: recognize Chinese ordinal numbers.

//! Chinese ordinals in file names. Normalize each name independently so comparisons stay
//! transitive even when a directory mixes Chinese numerals, decimal digits and ordinary words.

use std::borrow::Cow;
use std::fmt::Write as _;

/// A numbered heading ("二、练习") or a number on its own ("十.txt"). Keep ordinary
/// names starting with a numeral ("三国演义") under their original pinyin initial.
pub(crate) fn leading(name: &str) -> Option<(u16, &str)> {
    let (n, rest) = read_number(name)?;
    (!rest.starts_with(char::is_alphanumeric)).then_some((n, rest))
}

fn read_number(text: &str) -> Option<(u16, &str)> {
    let rest = text.trim_start_matches(|c| "零〇一二三四五六七八九十百千".contains(c));
    let n = number(&text[..text.len() - rest.len()])?;
    Some((n, rest))
}

/// Keep the original spelling for display and tie-breaking. Only allocate for a match.
pub(crate) fn normalize(name: &str) -> Cow<'_, str> {
    if name.is_ascii() {
        return Cow::Borrowed(name);
    }
    let mut out = String::new();
    let mut copied = 0;
    if let Some((n, rest)) = leading(name) {
        out.reserve(name.len());
        let _ = write!(out, "{n}");
        copied = name.len() - rest.len();
    }
    for (start, marker) in name.match_indices('第') {
        let digits = start + marker.len();
        let Some((n, rest)) = read_number(&name[digits..]) else {
            continue;
        };
        // Require a counter or a boundary: leave words like 第三方 and 第一手 alone.
        if rest.starts_with(|c: char| {
            c.is_alphanumeric()
                && !"次章节節集回卷部册冊期课課讲講季篇单單场場轮輪版组組页頁题題天周年届屆套"
                    .contains(c)
        }) {
            continue;
        }
        if copied == 0 {
            out.reserve(name.len());
        }
        out.push_str(&name[copied..digits]);
        let _ = write!(out, "{n}");
        copied = name.len() - rest.len();
    }
    if copied == 0 {
        return Cow::Borrowed(name);
    }
    out.push_str(&name[copied..]);
    Cow::Owned(out)
}

/// Standard place notation up to 9999. A skipped place needs 零, and only a leading 十
/// can omit its 一. Reject the entire run on ambiguous input such as 一百二.
fn number(s: &str) -> Option<u16> {
    if matches!(s, "零" | "〇") {
        return Some(0);
    }
    let mut chars = s.chars().peekable();
    let mut value = 0;
    let mut previous = 0;
    while chars.peek().is_some() {
        let gap = chars.next_if(|c| matches!(c, '零' | '〇')).is_some();
        let digit = if previous == 0 && chars.peek() == Some(&'十') {
            1
        } else {
            let c = chars.next()?;
            u16::try_from("一二三四五六七八九".chars().position(|d| d == c)?).ok()? + 1
        };
        let place = match chars.next() {
            Some('千') => 1000,
            Some('百') => 100,
            Some('十') => 10,
            None => 1,
            _ => return None,
        };
        if (previous != 0 && place >= previous) || gap != (previous > place * 10) {
            return None;
        }
        value += digit * place;
        previous = place;
    }
    (value != 0).then_some(value)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn place_values_and_multiple_ordinals() {
        for (name, key) in [
            ("二、第一课", "2、第1课"),
            ("十.txt", "10.txt"),
            ("二十一", "21"),
            ("第零次", "第0次"),
            ("第十次上机.docx", "第10次上机.docx"),
            ("课程第十一讲.pdf", "课程第11讲.pdf"),
            ("第十九章第二十节", "第19章第20节"),
            ("第一百零二回", "第102回"),
            ("第一千零一十期", "第1010期"),
            ("第九千九百九十九", "第9999"),
        ] {
            assert_eq!(normalize(name), key);
        }
    }

    #[test]
    fn ordinary_names_and_ambiguous_numbers_are_borrowed() {
        for name in [
            "file10",
            "三国演义",
            "五四运动",
            "十一月",
            "第三方",
            "第一手资料",
            "第2次",
            "第章",
            "第一二章",
            "第百次",
            "第十十次",
            "第一百二次",
            "第零一次",
            "第三万章",
            "第十一2章",
            "第九千九千次",
        ] {
            assert!(matches!(normalize(name), Cow::Borrowed(_)), "{name}");
        }
    }
}

//! Formatting, durations, time, randomness, custom ids and pages.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::time::Duration;

use zaun_bot::duration::{self, DurationError};
use zaun_bot::{Pages, Rng, custom_id, markdown, mention, text, time};

#[test]
fn markdown_escapes_what_the_client_renders() {
    assert_eq!(
        markdown::escape("a*b_c~d`e|f<@x>[l](u) \\ @everyone"),
        r"a\*b\_c\~d\`e\|f\<\@x>\[l](u) \\ \@everyone"
    );
    assert_eq!(
        markdown::escape("# title\n- item\n  > quote\nx - y"),
        "\\# title\n\\- item\n  \\> quote\nx - y"
    );
    assert_eq!(markdown::code("plain"), "`plain`");
    assert_eq!(markdown::code("two\nlines"), "`two lines`");
    assert_eq!(
        markdown::code_block("rust", "fn main() {}"),
        "```rust\nfn main() {}\n```"
    );
    assert_eq!(
        markdown::code_block("", "a```b\n"),
        "```\na`\u{200b}``b\n```"
    );
    assert_eq!(markdown::quote("a\nb"), "> a\n> b");
    assert_eq!(markdown::bold("x"), "**x**");
    assert_eq!(markdown::spoiler("x"), "||x||");
    assert_eq!(markdown::subtext("x"), "-# x");
    assert_eq!(
        markdown::link("[docs]", "https://zaun.chat"),
        "[docs](https://zaun.chat)"
    );
    assert_eq!(mention::channel("C"), "<#C>");
}

#[test]
fn text_helpers() {
    assert_eq!(text::plural(1, "vote", "votes"), "1 vote");
    assert_eq!(text::plural(0_usize, "vote", "votes"), "0 votes");
    assert_eq!(text::plural(-1_i64, "vote", "votes"), "-1 votes");
    assert_eq!(text::truncate("héllo", 5), "héllo");
    assert_eq!(text::truncate("héllo!", 5), "héll…");
    assert_eq!(text::truncate("abc", 0), "");
    assert_eq!(
        text::fill("{member} joined {x}", &[("member", "<@A>")]),
        "<@A> joined {x}"
    );
    assert_eq!(text::split_list("a, b,,c"), ["a", "b", "c"]);
    assert_eq!(text::split_list("1,000 | 2,000"), ["1,000", "2,000"]);
    assert_eq!(
        text::key_values(&[("By", "Sam"), ("Reason", "spam")]),
        "**By:** Sam\n**Reason:** spam"
    );
    let id = "AAAAAAAAAAAAAAAAAAAAAQ";
    assert_eq!(text::member_id(&format!(" <@!{id}> ")).as_deref(), Some(id));
    assert_eq!(text::member_id(id).as_deref(), Some(id));
    assert_eq!(text::member_id("<@nope>"), None);
}

#[test]
fn durations_parse_like_the_official_bots() {
    let s = Duration::from_secs;
    assert_eq!(duration::parse("10m"), Ok(s(600)));
    assert_eq!(duration::parse("1h30m"), Ok(s(5400)));
    assert_eq!(
        duration::parse(" 2 Days, 3 hours "),
        Ok(s(2 * 86_400 + 3 * 3600))
    );
    assert_eq!(
        duration::parse("1w 1d 1h 1m 1s"),
        Ok(s(604_800 + 86_400 + 3661))
    );
    assert_eq!(duration::parse("90 secs"), Ok(s(90)));
    assert_eq!(duration::parse(""), Err(DurationError::Empty));
    assert_eq!(duration::parse("10"), Err(DurationError::MissingUnit(10)));
    assert_eq!(
        duration::parse("3y"),
        Err(DurationError::UnknownUnit("y".into()))
    );
    assert!(matches!(
        duration::parse("soon"),
        Err(DurationError::Invalid(_))
    ));
    assert!(matches!(
        duration::parse("99999999999999999999w"),
        Err(DurationError::TooLong(_))
    ));
    assert!(matches!(
        duration::parse("9999999999999999w"),
        Err(DurationError::TooLong(_))
    ));
    let within = |t| duration::parse_within(t, s(60), s(28 * 86_400));
    assert_eq!(within("5m"), Ok(s(300)));
    assert_eq!(within("30s"), Err(DurationError::TooShort(s(60))));
    assert_eq!(within("5w"), Err(DurationError::TooLong(s(28 * 86_400))));
    assert_eq!(
        within("5w").unwrap_err().to_string(),
        "That is too long: at most 4 weeks."
    );
    assert_eq!(
        duration::parse("10").unwrap_err().to_string(),
        "10 what? Add a unit: 10m, 10h or 10d."
    );
}

#[test]
fn durations_format_back() {
    let s = Duration::from_secs;
    for text in ["1h 30m", "2w 1d", "45s", "1d 1s"] {
        assert_eq!(duration::format(duration::parse(text).unwrap()), text);
    }
    assert_eq!(duration::format(Duration::ZERO), "0s");
    assert_eq!(duration::describe(s(3600 + 120 + 5), 2), "1 hour 2 minutes");
    assert_eq!(duration::describe(s(86_400 + 5), 2), "1 day 5 seconds");
    assert_eq!(duration::describe(s(0), 2), "0 seconds");
}

#[test]
fn times() {
    let now = 1_765_375_380_000;
    assert_eq!(time::utc(now), "2025-12-10 14:03 UTC");
    assert_eq!(time::utc(0), "1970-01-01 00:00 UTC");
    assert_eq!(time::utc(951_782_400_000), "2000-02-29 00:00 UTC");
    assert_eq!(time::ago(now - 30_000, now), "just now");
    assert_eq!(time::ago(now - 60_000, now), "1 minute ago");
    assert_eq!(time::ago(now - 2 * 86_400_000, now), "2 days ago");
    assert_eq!(time::ago(now - 90 * 86_400_000, now), "3 months ago");
    assert_eq!(time::until(now + 30_000, now), "in 30 seconds");
    assert_eq!(time::until(now, now), "now");
    assert!(time::now_ms() > now);
}

#[test]
fn rng_is_repeatable_and_in_range() {
    // SplitMix64's reference outputs for seed 0; the TypeScript SDK's `Rng` gives the same.
    let mut zero = Rng::seeded(0);
    assert_eq!(
        (zero.next_u64(), zero.next_u64()),
        (0xe220_a839_7b1d_cdaf, 0x6e78_9e6a_a1b9_65f4)
    );
    let mut a = Rng::seeded(1);
    let mut b = Rng::seeded(1);
    assert_eq!((a.next_u64(), a.next_u64()), (b.next_u64(), b.next_u64()));
    let mut rng = Rng::seeded(99);
    let mut seen = [0u32; 6];
    for _ in 0..6000 {
        let r = rng.range(6, 1);
        assert!((1..=6).contains(&r));
        seen[usize::try_from(r - 1).unwrap()] += 1;
    }
    assert!(seen.iter().all(|n| *n > 800), "roughly uniform: {seen:?}");
    assert_eq!(rng.below(0), 0);
    let _full_range = rng.range(i64::MIN, i64::MAX); // no overflow
    assert!(rng.pick::<u8>(&[]).is_none());
    let mut v: Vec<u32> = (0..50).collect();
    rng.shuffle(&mut v);
    let mut sorted = v.clone();
    sorted.sort_unstable();
    assert_eq!(sorted, (0..50).collect::<Vec<_>>());
    assert_ne!(v, sorted);
    let winners = rng.sample(&["a", "b", "c"], 2);
    assert_eq!(winners.len(), 2);
    assert_ne!(winners[0], winners[1]);
    assert!(!rng.chance(0.0) && rng.chance(1.0));
    assert_ne!(Rng::new().next_u64(), Rng::new().next_u64());
}

#[test]
fn custom_ids_round_trip() {
    let id = custom_id::make("vote", &["P1", "3"]).unwrap();
    assert_eq!(id, "vote:P1:3");
    let (name, mut args) = custom_id::split(&id);
    assert_eq!(
        (name, args.next(), args.parse::<u8>(), args.next()),
        ("vote", Some("P1"), Some(3), None)
    );
    assert!(args.is_empty());
    let note = custom_id::make("note", &["a", "b:c"]).unwrap();
    let (_, mut rest) = custom_id::split(&note);
    assert_eq!((rest.next(), rest.rest()), (Some("a"), Some("b:c")));
    assert_eq!(
        custom_id::split("open"),
        ("open", custom_id::Args::default())
    );
    assert!(custom_id::make("a:b", &[] as &[&str]).is_err());
    assert!(custom_id::make("x", &["a:b", "c"]).is_err());
    assert!(custom_id::make("x", &["y".repeat(100)]).is_err());
}

#[test]
fn pages() {
    let lines: Vec<String> = (1..=25).map(|n| format!("line {n}")).collect();
    let pages = Pages::new(lines.clone(), 10);
    assert_eq!(pages.len(), 3);
    assert_eq!(pages.page(0).lines().count(), 10);
    assert_eq!(pages.page(9), pages.page(2));
    let row = pages.buttons("page", "k", 0).unwrap().build();
    let ids: Vec<(Option<String>, bool)> = row
        .components
        .iter()
        .map(|c| match c {
            zaun_bot::types::RowItem::Button(b) => (b.custom_id.clone(), b.disabled),
            _ => (None, false),
        })
        .collect();
    assert_eq!(
        ids,
        [
            (Some("page:k:0".into()), true),
            (Some("page:k:0:at".into()), true),
            (Some("page:k:1".into()), false)
        ]
    );
    assert!(Pages::new(["one"], 10).buttons("page", "k", 0).is_none());
    assert_eq!(Pages::new(Vec::<String>::new(), 5).len(), 1);
    let by_len = Pages::by_length(["aaaa", "bbbb", "cccc", "dddddddddd"], 9);
    assert_eq!(
        by_len,
        Pages::from_pages(vec!["aaaa\nbbbb".into(), "cccc".into(), "dddddddd…".into()])
    );
}

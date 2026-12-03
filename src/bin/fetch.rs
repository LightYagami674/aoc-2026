use std::env;
use std::fs;
use std::path::Path;
use std::process::{self, Command};

const YEAR: u16 = 2026;
const USER_AGENT: &str = "https://github.com/LightYagami674/aoc-2026";

fn main() {
    if let Err(err) = run() {
        eprintln!("Error: {err}");
        process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let args: Vec<String> = env::args().skip(1).collect();
    let (day, refresh) = parse_args(&args)?;
    let session = load_session()?;

    fs::create_dir_all("inputs").map_err(|e| format!("failed to create inputs/: {e}"))?;
    fs::create_dir_all("puzzles").map_err(|e| format!("failed to create puzzles/: {e}"))?;
    fs::create_dir_all("src/bin").map_err(|e| format!("failed to create src/bin/: {e}"))?;

    let input_path = format!("inputs/day{day:02}.txt");
    if !Path::new(&input_path).exists() {
        let url = format!("https://adventofcode.com/{YEAR}/day/{day}/input");
        let body = curl_get(&url, &session)?;
        fs::write(&input_path, body)
            .map_err(|e| format!("failed to write {input_path}: {e}"))?;
        println!("Wrote {input_path}");
    } else {
        println!("Cached {input_path} (already exists)");
    }

    let puzzle_path = format!("puzzles/day{day:02}.md");
    let puzzle_md = if refresh || !Path::new(&puzzle_path).exists() {
        let url = format!("https://adventofcode.com/{YEAR}/day/{day}");
        let html = curl_get(&url, &session)?;
        let markdown = html_to_markdown(&html)?;
        fs::write(&puzzle_path, &markdown)
            .map_err(|e| format!("failed to write {puzzle_path}: {e}"))?;
        println!("Wrote {puzzle_path}");
        markdown
    } else {
        println!("Cached {puzzle_path} (use --refresh to update)");
        fs::read_to_string(&puzzle_path)
            .map_err(|e| format!("failed to read {puzzle_path}: {e}"))?
    };

    ensure_part_template(day, 1)?;
    if has_part2(&puzzle_md) {
        ensure_part_template(day, 2)?;
    }

    Ok(())
}

fn parse_args(args: &[String]) -> Result<(u8, bool), String> {
    let mut day: Option<u8> = None;
    let mut refresh = false;

    for arg in args {
        match arg.as_str() {
            "--refresh" => refresh = true,
            "-h" | "--help" => {
                println!("Usage: cargo run --bin fetch -- [DAY] [--refresh]");
                process::exit(0);
            }
            other if other.starts_with('-') => {
                return Err(format!("unknown flag '{other}'. Usage: cargo run --bin fetch -- [DAY] [--refresh]"));
            }
            raw_day => {
                if day.is_some() {
                    return Err("multiple day arguments provided. Usage: cargo run --bin fetch -- [DAY] [--refresh]".into());
                }
                let parsed: u8 = raw_day
                    .parse()
                    .map_err(|_| format!("invalid day '{raw_day}': expected integer 1..=25"))?;
                if !(1..=25).contains(&parsed) {
                    return Err(format!("day {parsed} out of range: expected 1..=25"));
                }
                day = Some(parsed);
            }
        }
    }

    let resolved_day = match day {
        Some(d) => d,
        None => current_est_day()?,
    };
    Ok((resolved_day, refresh))
}

fn current_est_day() -> Result<u8, String> {
    let out = Command::new("date")
        .env("TZ", "America/New_York")
        .arg("+%m %d")
        .output()
        .map_err(|e| format!("failed to invoke 'date': {e}"))?;

    if !out.status.success() {
        return Err("failed to read current EST date; pass DAY explicitly".into());
    }

    let text = String::from_utf8_lossy(&out.stdout);
    let mut parts = text.split_whitespace();
    let month: u8 = parts
        .next()
        .and_then(|s| s.parse().ok())
        .ok_or_else(|| "unexpected date output; pass DAY explicitly".to_string())?;
    let day: u8 = parts
        .next()
        .and_then(|s| s.parse().ok())
        .ok_or_else(|| "unexpected date output; pass DAY explicitly".to_string())?;

    if month != 12 || !(1..=25).contains(&day) {
        return Err(format!(
            "today in America/New_York is {month:02}/{day:02}, outside Dec 1..=25; pass DAY explicitly (e.g. 'cargo run --bin fetch -- 1')"
        ));
    }
    Ok(day)
}

fn load_session() -> Result<String, String> {
    if let Ok(val) = env::var("AOC_SESSION") {
        let trimmed = val.trim();
        if !trimmed.is_empty() {
            return Ok(trimmed.to_string());
        }
    }

    let home = env::var("HOME").map_err(|_| "HOME environment variable is not set".to_string())?;

    let env_path = format!("{home}/.config/aoc/session.env");
    if let Ok(contents) = fs::read_to_string(&env_path) {
        if let Some(token) = parse_session_env(&contents) {
            return Ok(token);
        }
    }

    let raw_path = format!("{home}/.config/aoc/session");
    if let Ok(contents) = fs::read_to_string(&raw_path) {
        if let Some(line) = contents.lines().map(str::trim).find(|l| !l.is_empty() && !l.starts_with('#')) {
            return Ok(line.to_string());
        }
    }

    Err(
        "Advent of Code session cookie not found. Set AOC_SESSION='<cookie>' in ~/.config/aoc/session.env (mode 0600)."
            .into(),
    )
}

/// Extracts `AOC_SESSION` from a dotenv-formatted file, stripping optional quotes.
fn parse_session_env(contents: &str) -> Option<String> {
    let mut result = None;
    for raw_line in contents.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some(rest) = line.strip_prefix("AOC_SESSION=") {
            let val = rest.trim();
            let unquoted = if val.len() >= 2
                && ((val.starts_with('\'') && val.ends_with('\''))
                    || (val.starts_with('"') && val.ends_with('"')))
            {
                &val[1..val.len() - 1]
            } else {
                val
            };
            let trimmed = unquoted.trim();
            if !trimmed.is_empty() {
                result = Some(trimmed.to_string());
            }
        }
    }
    result
}

fn curl_get(url: &str, session: &str) -> Result<String, String> {
    let cookie_header = format!("Cookie: session={session}");
    let ua_header = format!("User-Agent: {USER_AGENT}");
    let out = Command::new("/usr/bin/curl")
        .args(["-fsS", "-H", &cookie_header, "-H", &ua_header, url])
        .output()
        .map_err(|e| format!("failed to run /usr/bin/curl: {e}"))?;

    if !out.status.success() {
        let stderr = String::from_utf8_lossy(&out.stderr);
        return Err(format!(
            "curl failed for {url} ({}): {}",
            out.status,
            stderr.trim()
        ));
    }

    String::from_utf8(out.stdout)
        .map_err(|e| format!("response from {url} was not valid UTF-8: {e}"))
}

fn ensure_part_template(day: u8, part: u8) -> Result<(), String> {
    let template_path = format!("src/bin/day{day:02}_part{part}.rs");
    if !Path::new(&template_path).exists() {
        let template = render_part_template(day, part);
        fs::write(&template_path, template)
            .map_err(|e| format!("failed to write {template_path}: {e}"))?;
        println!("Created {template_path}");
    } else {
        println!("Preserved {template_path} (already exists)");
    }
    Ok(())
}

fn has_part2(puzzle_md: &str) -> bool {
    puzzle_md.contains("Part Two")
}

fn render_part_template(day: u8, part: u8) -> String {
    format!(
        r#"use std::time::Instant;

const DAY: u8 = {day};

fn solve(_input: &str) -> i64 {{
    todo!()
}}

fn main() {{
    let input = aoc_2026::read_input(DAY);
    let t = Instant::now();
    println!("Day {{DAY}} Part {part}: {{}} ({{:?}})", solve(&input), t.elapsed());
}}
"#
    )
}

/// Extracts all `<article class="day-desc">...</article>` sections and converts them to Markdown.
fn html_to_markdown(html: &str) -> Result<String, String> {
    let articles = extract_day_articles(html);
    if articles.is_empty() {
        return Err("no <article class=\"day-desc\"> found in response (is the session cookie valid or puzzle unlocked?)".into());
    }

    let sections: Vec<String> = articles
        .into_iter()
        .map(convert_article_html)
        .filter(|s| !s.is_empty())
        .collect();

    Ok(format!("{}\n", sections.join("\n\n---\n\n")))
}

fn extract_day_articles(html: &str) -> Vec<&str> {
    let mut articles = Vec::new();
    let marker = "<article class=\"day-desc\">";
    let mut cursor = 0;

    while let Some(rel_start) = html[cursor..].find(marker) {
        let start = cursor + rel_start + marker.len();
        if let Some(rel_end) = html[start..].find("</article>") {
            let end = start + rel_end;
            articles.push(&html[start..end]);
            cursor = end + "</article>".len();
        } else {
            break;
        }
    }
    articles
}

fn convert_article_html(article: &str) -> String {
    let mut out = String::new();
    let mut in_pre = false;
    let mut in_code = false;
    let mut in_link_href: Option<String> = None;
    let mut link_text = String::new();
    let mut i = 0;

    while i < article.len() {
        if article.as_bytes()[i] == b'<' {
            let Some(close_rel) = article[i..].find('>') else {
                break;
            };
            let raw_tag = &article[i + 1..i + close_rel];
            i += close_rel + 1;

            let tag_trimmed = raw_tag.trim();
            let is_closing = tag_trimmed.starts_with('/');
            let tag_body = tag_trimmed.trim_start_matches('/').trim();
            let tag_name = tag_body
                .split(|c: char| c.is_whitespace() || c == '/')
                .next()
                .unwrap_or("")
                .to_ascii_lowercase();

            match (is_closing, tag_name.as_str()) {
                (false, "h2") => {
                    ensure_blank_line(&mut out);
                    out.push_str("## ");
                }
                (true, "h2") => {
                    out.push_str("\n\n");
                }
                (false, "p") => {
                    ensure_blank_line(&mut out);
                }
                (true, "p") => {
                    out.push_str("\n\n");
                }
                (false, "pre") => {
                    ensure_blank_line(&mut out);
                    out.push_str("```\n");
                    in_pre = true;
                }
                (true, "pre") => {
                    if !out.ends_with('\n') {
                        out.push('\n');
                    }
                    out.push_str("```\n\n");
                    in_pre = false;
                }
                (false, "code") => {
                    if !in_pre {
                        push_target(&mut out, &mut link_text, in_link_href.is_some(), "`");
                    }
                    in_code = true;
                }
                (true, "code") => {
                    if !in_pre {
                        push_target(&mut out, &mut link_text, in_link_href.is_some(), "`");
                    }
                    in_code = false;
                }
                (false, "em") | (true, "em") | (false, "strong") | (true, "strong") => {
                    if !in_pre {
                        push_target(&mut out, &mut link_text, in_link_href.is_some(), "**");
                    }
                }
                (false, "ul") => {
                    ensure_blank_line(&mut out);
                }
                (true, "ul") => {
                    if !out.ends_with("\n\n") {
                        out.push('\n');
                    }
                }
                (false, "li") => {
                    if !out.is_empty() && !out.ends_with('\n') {
                        out.push('\n');
                    }
                    out.push_str("- ");
                }
                (true, "li") => {
                    if !out.ends_with('\n') {
                        out.push('\n');
                    }
                }
                (false, "a") => {
                    if let Some(href) = extract_attr(tag_body, "href") {
                        in_link_href = Some(normalize_aoc_url(&href));
                        link_text.clear();
                    }
                }
                (true, "a") => {
                    if let Some(href) = in_link_href.take() {
                        out.push('[');
                        out.push_str(link_text.trim());
                        out.push_str("](");
                        out.push_str(&href);
                        out.push(')');
                        link_text.clear();
                    }
                }
                _ => {}
            }
        } else {
            let next_tag = article[i..].find('<').map(|rel| i + rel).unwrap_or(article.len());
            let decoded = decode_entities(&article[i..next_tag]);
            if in_pre || in_code {
                push_target(&mut out, &mut link_text, in_link_href.is_some(), &decoded);
            } else {
                let collapsed = collapse_inline_ws(&decoded);
                if !collapsed.is_empty() {
                    if in_link_href.is_some() {
                        link_text.push_str(&collapsed);
                    } else {
                        if collapsed == " " && (out.is_empty() || out.ends_with('\n') || out.ends_with(' ')) {
                            // Avoid leading spaces on fresh lines or doubled spaces across tag boundaries.
                        } else {
                            out.push_str(&collapsed);
                        }
                    }
                }
            }
            i = next_tag;
        }
    }

    out.lines()
        .map(str::trim_end)
        .collect::<Vec<_>>()
        .join("\n")
        .trim()
        .to_string()
}

fn push_target(out: &mut String, link_text: &mut String, in_link: bool, s: &str) {
    if in_link {
        link_text.push_str(s);
    } else {
        out.push_str(s);
    }
}

fn ensure_blank_line(out: &mut String) {
    if out.is_empty() {
        return;
    }
    if out.ends_with("\n\n") {
        return;
    }
    if out.ends_with('\n') {
        out.push('\n');
    } else {
        out.push_str("\n\n");
    }
}

fn extract_attr(tag_body: &str, attr: &str) -> Option<String> {
    let needle = format!("{attr}=");
    let pos = tag_body.find(&needle)?;
    let after = tag_body[pos + needle.len()..].trim_start();
    let quote = after.chars().next()?;
    if quote == '"' || quote == '\'' {
        let rest = &after[1..];
        let end = rest.find(quote)?;
        Some(rest[..end].to_string())
    } else {
        let end = after.find(char::is_whitespace).unwrap_or(after.len());
        Some(after[..end].to_string())
    }
}

fn normalize_aoc_url(href: &str) -> String {
    if href.starts_with('/') {
        format!("https://adventofcode.com{href}")
    } else {
        href.to_string()
    }
}

fn collapse_inline_ws(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut prev_ws = false;
    for ch in s.chars() {
        if ch.is_whitespace() {
            if !prev_ws {
                out.push(' ');
                prev_ws = true;
            }
        } else {
            out.push(ch);
            prev_ws = false;
        }
    }
    out
}

fn decode_entities(s: &str) -> String {
    s.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&apos;", "'")
        .replace("&nbsp;", " ")
        .replace("&amp;", "&")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_session_env_variants() {
        assert_eq!(
            parse_session_env("AOC_SESSION='abc123'\n"),
            Some("abc123".into())
        );
        assert_eq!(
            parse_session_env("OTHER=1\nAOC_SESSION=\"xyz789\"\n"),
            Some("xyz789".into())
        );
        assert_eq!(
            parse_session_env("# comment\nAOC_SESSION=plain_token\n"),
            Some("plain_token".into())
        );
        assert_eq!(parse_session_env("AOC_SESSION=''\n"), None);
    }

    #[test]
    fn test_html_to_markdown_single_and_two_parts() {
        let html = r#"
        <html><body><main>
        <article class="day-desc"><h2>--- Day 1: Sample ---</h2><p>First <em>important</em> and <code>1 &lt; 2</code>.</p>
        <pre><code>1000
2000</code></pre>
        <ul><li>Item <code>a</code></li><li>See <a href="/2026/about">about</a></li></ul></article>
        <article class="day-desc"><h2 id="part2">--- Part Two ---</h2><p>Second part.</p></article>
        </main></body></html>
        "#;

        let md = html_to_markdown(html).expect("should parse articles");
        assert!(md.contains("## --- Day 1: Sample ---"));
        assert!(md.contains("First **important** and `1 < 2`."));
        assert!(md.contains("```\n1000\n2000\n```"));
        assert!(md.contains("- Item `a`"));
        assert!(md.contains("- See [about](https://adventofcode.com/2026/about)"));
        assert!(md.contains("---\n\n## --- Part Two ---"));
        assert!(has_part2(&md));
        assert!(!has_part2("## --- Day 1: Sample ---\n\nOnly part one."));
    }

    #[test]
    fn test_render_part_template_has_no_tests() {
        let p1 = render_part_template(1, 1);
        let p2 = render_part_template(1, 2);
        assert!(p1.contains("Day {DAY} Part 1:"));
        assert!(p2.contains("Day {DAY} Part 2:"));
        assert!(!p1.contains("#[cfg(test)]"));
        assert!(!p2.contains("#[cfg(test)]"));
    }
}

//! Reads `tests/TESTS.md`, which the agent and the player write: one title per test, then `- Checks:`, `- Run:`, `- Expect:`
//! and `- Look:` lines. Without a `Run` line, a test is free text: the player describes it in their own words.

use serde_json::Value;

pub const FILE: &str = "tests/TESTS.md";

#[derive(Default, Debug, PartialEq)]
pub struct Test {
    pub title: String,
    pub checks: String,
    /// Options of `fablecart run`. Missing when no run proves it: for a person, or not completed by the agent yet.
    pub options: Option<Vec<String>>,
    pub expected: Vec<Expected>,
    /// What to look at in the report or the pictures: no command can judge it.
    pub look: Vec<String>,
}

/// `lost max = 0`: a value given to `watch`, what to take of it, and what it must be.
#[derive(Debug, PartialEq)]
pub struct Expected {
    text: String,
    name: String,
    field: &'static str,
    sign: &'static str,
    value: f64,
}

const FIELDS: [&str; 5] = ["last", "first", "min", "max", "changes"];
/// The longest first: `<=` also starts as `<`.
const SIGNS: [&str; 6] = ["!=", "<=", ">=", "=", "<", ">"];

impl Expected {
    fn parse(text: &str) -> Option<Self> {
        let (at, sign) = text.char_indices().find_map(|(i, _)| SIGNS.iter().find(|s| text[i..].starts_with(*s)).map(|s| (i, *s)))?;
        let value = match text[at + sign.len()..].trim() {
            "true" => 1.0,
            "false" => 0.0,
            number => number.parse().ok()?,
        };
        let left = text[..at].trim();
        let (name, field) = FIELDS.iter().find_map(|f| Some((left.strip_suffix(f)?.strip_suffix(' ')?.trim(), *f))).unwrap_or((left, "last"));
        (!name.is_empty()).then(|| Self { text: text.into(), name: name.into(), field, sign, value })
    }

    /// Why the report is not the expected one.
    pub fn problem(&self, report: &Value) -> Option<String> {
        let watched = &report["watched"];
        let Some(value) = watched[&self.name][self.field].as_f64() else {
            let names: Vec<&str> = watched.as_object().into_iter().flatten().map(|(name, _)| name.as_str()).collect();
            return Some(format!("{}: the game never watched \"{}\", only: {}", self.text, self.name, names.join(", ")));
        };
        let right = match self.sign {
            "=" => value == self.value,
            "!=" => value != self.value,
            "<" => value < self.value,
            "<=" => value <= self.value,
            ">" => value > self.value,
            _ => value >= self.value,
        };
        (!right).then(|| format!("{}: {} is {value}, timeline {}", self.text, self.field, watched[&self.name]["timeline"].as_str().unwrap_or("?")))
    }
}

/// Words as in a terminal: quotes keep spaces.
fn words(line: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut word: Option<String> = None;
    let mut quote = None;
    for letter in line.chars() {
        match quote {
            Some(end) if letter == end => quote = None,
            None if letter == '"' || letter == '\'' => {
                quote = Some(letter);
                word.get_or_insert_default();
            }
            None if letter.is_whitespace() => found.extend(word.take()),
            _ => word.get_or_insert_default().push(letter),
        }
    }
    found.extend(word);
    found
}

pub fn parse(text: &str) -> Result<Vec<Test>, String> {
    let mut sections: Vec<(&str, Vec<(usize, &str)>)> = Vec::new();
    for (i, line) in text.lines().enumerate() {
        if let Some(title) = line.strip_prefix("## ") {
            sections.push((title.trim(), vec![]));
        } else if let Some((_, lines)) = sections.last_mut().filter(|_| !line.trim().is_empty()) {
            lines.push((i + 1, line.trim()));
        }
    }
    sections.into_iter().map(|(title, lines)| parse_test(title, &lines)).collect()
}

fn parse_test(title: &str, lines: &[(usize, &str)]) -> Result<Test, String> {
    let mut test = Test { title: title.into(), ..Default::default() };
    let settings: Vec<(usize, &str, &str)> = lines
        .iter()
        .filter_map(|(line, text)| text.strip_prefix("- ")?.split_once(':').map(|(key, value)| (*line, key.trim(), value.trim().trim_matches('`').trim())))
        .collect();
    if !settings.iter().any(|(_, key, _)| *key == "Run") {
        // Written by the player, or for a person: no form to respect.
        test.checks = lines.iter().map(|(_, text)| text.trim_start_matches("- ").trim_start_matches("Checks: ")).collect::<Vec<_>>().join("\n");
        return Ok(test);
    }
    for (line, key, value) in settings {
        let error = |message: String| format!("{FILE}:{line}: {message}");
        match key {
            "Checks" => test.checks = value.into(),
            "Run" if test.options.is_some() => return Err(error("a test has one Run line: give the second one its own title".into())),
            "Run" => {
                // The agent may write the full path of the command.
                let options = value.split_once("fablecart run").filter(|(folder, _)| folder.is_empty() || folder.ends_with('/')).map(|(_, options)| options);
                let options = options.ok_or_else(|| error("expected fablecart run, then its options".into()))?;
                test.options = Some(words(options));
            }
            "Expect" => test.expected.push(Expected::parse(value).ok_or_else(|| {
                error(format!("\"{value}\" is not understood: expected NAME = VALUE or NAME min|max|first|changes >= VALUE, with a name given to watch. Use Look for a sentence"))
            })?),
            "Look" => test.look.push(value.into()),
            _ => return Err(error(format!("\"{key}\" is not understood: expected Checks, Run, Expect or Look"))),
        }
    }
    Ok(test)
}

#[cfg(test)]
mod checks {
    use super::*;

    #[test]
    fn a_file_gives_its_tests() {
        let tests = parse("# Tests\n- Free: text\n## Win\n- Checks: it can be won\n- Run: `fablecart run --press \"30 a; 40 b\" --frames 60`\n- Expect: friend hearts min >= 1\n- Look: the sheet\n## By ear\n- Music: not too loud\n").unwrap();
        assert_eq!(tests[0].options.as_ref().unwrap(), &["--press", "30 a; 40 b", "--frames", "60"]);
        assert_eq!((tests.len(), tests[0].look.len(), &tests[1].options), (2, 1, &None));
        let expected = &tests[0].expected[0];
        assert_eq!((expected.name.as_str(), expected.field, expected.sign, expected.value), ("friend hearts", "min", ">=", 1.0));
        let report = |min: i32| serde_json::json!({ "watched": { "friend hearts": { "min": min, "timeline": "0=0" } } });
        assert_eq!(expected.problem(&report(1)), None);
        assert_eq!(expected.problem(&report(0)).unwrap(), "friend hearts min >= 1: min is 0, timeline 0=0");
        assert!(Expected::parse("won = 1").unwrap().problem(&report(1)).unwrap().contains("only: friend hearts"));
    }

    #[test]
    fn the_player_writes_as_they_like() {
        let tests = parse("## Le boss\n\nIl doit être difficile.\n- Expect: pas plus de 3 minutes\n").unwrap();
        assert_eq!((tests[0].checks.as_str(), &tests[0].options), ("Il doit être difficile.\nExpect: pas plus de 3 minutes", &None));
    }

    #[test]
    fn a_line_that_would_check_nothing_is_refused() {
        for (line, message) in [("Expects: won = 1", "\"Expects\""), ("Expect: the player wins", "not understood"), ("Run: play", "one Run line")] {
            let error = parse(&format!("## Win\n- Run: ~/share/current/fablecart run\n- {line}\n")).unwrap_err();
            assert!(error.starts_with("tests/TESTS.md:3:") && error.contains(message), "{error}");
        }
    }
}

//! The `.gitignore` files a tree holds, read here rather than by asking git.
//!
//! One meaning: a path is ignored when the last rule that matches it, walking the
//! `.gitignore` files from the top of the tree down, says so. Only the files at or below the
//! tree being read are looked at, so a repository above it cannot hide the folder a person
//! asked to see.

use std::fs;
use std::path::{Component, Path};

/// The rules of every `.gitignore` the tree holds, keyed by the folder they speak for.
#[derive(Debug, Default)]
pub struct Rules {
    /// `(folder relative to the tree, rules)`, in the order they were read: a deeper file
    /// comes later and therefore wins.
    files: Vec<(Vec<String>, Vec<Rule>)>,
}

/// The files of one folder, before the rules have said anything about them.
///
/// A folder at a time, not the whole tree: the walk leaves an ignored folder without opening
/// it, and it can only do that if the rules are asked one level deep.
#[derive(Debug)]
pub struct Files<'a> {
    root: &'a Path,
    rules: &'a Rules,
    found: Vec<Found>,
}

/// What a folder holds: a path, and whether it is a folder itself.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Found {
    pub path: std::path::PathBuf,
    pub folder: bool,
}

/// The paths a tree's rules leave out, of the files it was given.
pub trait GetGitIgnored {
    fn git_ignored(&self) -> Vec<std::path::PathBuf>;
}

/// The same files without the ones named: what a walk keeps.
pub trait Ignore: Sized {
    #[must_use]
    fn ignore(self, paths: &[std::path::PathBuf]) -> Self;
}

/// Both steps, for the caller that has nothing to say about the middle: the files a folder
/// holds, with its ignore rules already applied.
pub trait GitIgnore: GetGitIgnored + Ignore {
    #[must_use]
    fn git_ignore(self) -> Self {
        let ignored = self.git_ignored();
        self.ignore(&ignored)
    }
}

impl<'a> Files<'a> {
    /// The files of `folder`, read with `rules` as they stand: the folder's own rule file has
    /// to be in them already, which is why a walk reads it on the way in.
    pub fn read(root: &'a Path, folder: &Path, rules: &'a Rules) -> Self {
        let mut found: Vec<Found> = Vec::new();
        if let Ok(read) = fs::read_dir(folder) {
            for item in read.flatten() {
                found.push(Found {
                    folder: item.path().is_dir(),
                    path: item.path(),
                });
            }
        }
        found.sort_by(|left, right| left.path.cmp(&right.path));
        Self { root, rules, found }
    }

    pub fn found(&self) -> &[Found] {
        &self.found
    }
}

impl GetGitIgnored for Files<'_> {
    fn git_ignored(&self) -> Vec<std::path::PathBuf> {
        self.found
            .iter()
            .filter(|one| self.rules.ignored(self.root, &one.path, one.folder))
            .map(|one| one.path.clone())
            .collect()
    }
}

impl Ignore for Files<'_> {
    fn ignore(self, paths: &[std::path::PathBuf]) -> Self {
        let found = self
            .found
            .into_iter()
            .filter(|one| !paths.contains(&one.path))
            .collect();
        Self { found, ..self }
    }
}

impl GitIgnore for Files<'_> {}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Rule {
    /// The pattern split at `/`, so a segment can be matched without re-parsing.
    segments: Vec<String>,
    /// `!` in front: this path is not ignored after all.
    negated: bool,
    /// A trailing `/`: the pattern speaks about folders only.
    folder_only: bool,
    /// No `/` in the pattern: it matches a name at any depth below its folder.
    anywhere: bool,
}

impl Rules {
    /// Read the `.gitignore` a folder holds, if it holds one, as the rules for its children.
    pub fn read(&mut self, tree: &Path, folder: &Path) {
        let Ok(text) = fs::read_to_string(folder.join(".gitignore")) else {
            return;
        };
        let rules: Vec<Rule> = text.lines().filter_map(parse).collect();
        if rules.is_empty() {
            return;
        }
        let key = names(folder.strip_prefix(tree).unwrap_or(folder));
        self.files.push((key, rules));
    }

    /// Whether the tree ignores this path, the way git would with the same files.
    pub fn ignored(&self, tree: &Path, path: &Path, folder: bool) -> bool {
        let path = names(path.strip_prefix(tree).unwrap_or(path));
        let mut verdict = false;
        for (base, rules) in &self.files {
            let Some(rest) = under(&path, base) else {
                continue;
            };
            for rule in rules {
                if rule.folder_only && !folder {
                    continue;
                }
                if rule.hits(rest) {
                    verdict = !rule.negated;
                }
            }
        }
        verdict
    }
}

impl Rule {
    fn hits(&self, path: &[String]) -> bool {
        match self.segments.as_slice() {
            // a pattern with no slash speaks about a name wherever it stands: `build`
            // matches `build`, `a/build` and every file below an ignored `a/build`
            [] => false,
            [only] if self.anywhere => path.iter().any(|segment| segment_hits(only, segment)),
            segments => matches_head(segments, path),
        }
    }
}

/// The segments of the path under the rule's folder, or `None` when the path is elsewhere.
fn under<'a>(path: &'a [String], base: &[String]) -> Option<&'a [String]> {
    (path.len() >= base.len() && path[..base.len()] == *base).then(|| &path[base.len()..])
}

fn names(path: &Path) -> Vec<String> {
    path.components()
        .filter_map(|part| match part {
            Component::Normal(name) => Some(name.to_string_lossy().into_owned()),
            _ => None,
        })
        .collect()
}

/// Every segment, from the first, then nothing left over.
fn matches_head(pattern: &[String], path: &[String]) -> bool {
    match pattern.split_first() {
        None => path.is_empty(),
        Some((first, rest)) if first == "**" => {
            (0..=path.len()).any(|skip| matches_head(rest, &path[skip..]))
        }
        Some((first, rest)) => match path.split_first() {
            Some((head, tail)) => segment_hits(first, head) && matches_head(rest, tail),
            None => false,
        },
    }
}

/// One segment against one name, with `*`, `?` and `[abc]` the way git spells them.
fn segment_hits(pattern: &str, name: &str) -> bool {
    let pattern: Vec<char> = pattern.chars().collect();
    let name: Vec<char> = name.chars().collect();
    hits(&pattern, &name)
}

fn hits(pattern: &[char], name: &[char]) -> bool {
    let Some((first, rest)) = pattern.split_first() else {
        return name.is_empty();
    };
    match first {
        '*' => (0..=name.len()).any(|skip| hits(rest, &name[skip..])),
        '?' => !name.is_empty() && hits(rest, &name[1..]),
        '[' => {
            let Some(close) = pattern.iter().position(|character| *character == ']') else {
                return name.first().is_some_and(|head| *head == '[') && hits(rest, name);
            };
            let class = &pattern[1..close];
            let Some(head) = name.first() else {
                return false;
            };
            class_has(class, *head) && hits(&pattern[close + 1..], &name[1..])
        }
        literal => name.first() == Some(literal) && hits(rest, &name[1..]),
    }
}

fn class_has(class: &[char], character: char) -> bool {
    let (negated, class) = match class.split_first() {
        Some(('!' | '^', rest)) => (true, rest),
        _ => (false, class),
    };
    let mut found = false;
    let mut index = 0;
    while index < class.len() {
        if class.get(index + 1) == Some(&'-') && index + 2 < class.len() {
            if class[index] <= character && character <= class[index + 2] {
                found = true;
            }
            index += 3;
            continue;
        }
        if class[index] == character {
            found = true;
        }
        index += 1;
    }
    found != negated
}

/// One line of a `.gitignore`, or `None` for a line that says nothing.
fn parse(line: &str) -> Option<Rule> {
    let line = line.trim_end_matches('\r');
    let line = line.strip_prefix('\\').unwrap_or(line);
    if line.is_empty() || line.starts_with('#') {
        return None;
    }
    // trailing spaces are not part of a pattern unless they are escaped
    let line = line.trim_end_matches(' ');
    let (negated, line) = match line.strip_prefix('!') {
        Some(rest) => (true, rest),
        None => (false, line),
    };
    let (folder_only, line) = match line.strip_suffix('/') {
        Some(rest) => (true, rest),
        None => (false, line),
    };
    let anchored = line.starts_with('/') || line.contains('/');
    let line = line.trim_start_matches('/');
    if line.is_empty() {
        return None;
    }
    let segments: Vec<String> = line.split('/').map(ToOwned::to_owned).collect();
    Some(Rule {
        segments,
        negated,
        folder_only,
        anywhere: !anchored,
    })
}

#[cfg(test)]
mod tests {
    use super::Rules;

    fn tree(lines: &[(&str, &str)]) -> tempfile::TempDir {
        let tmp = tempfile::tempdir().unwrap();
        for (path, text) in lines {
            let file = tmp.path().join(path);
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(file, text).unwrap();
        }
        tmp
    }

    /// The rules of the tree's own file, and of the folders named.
    fn rules(tmp: &tempfile::TempDir, folders: &[&str]) -> Rules {
        let mut rules = Rules::default();
        rules.read(tmp.path(), tmp.path());
        for folder in folders {
            rules.read(tmp.path(), &tmp.path().join(folder));
        }
        rules
    }

    use super::{Files, GetGitIgnored, GitIgnore, Ignore};

    fn folder(tree: &tempfile::TempDir, rules: &Rules) -> Vec<String> {
        Files::read(tree.path(), tree.path(), rules)
            .git_ignore()
            .found()
            .iter()
            .map(|one| {
                one.path
                    .strip_prefix(tree.path())
                    .unwrap()
                    .to_string_lossy()
                    .into_owned()
            })
            .collect()
    }

    #[test]
    fn the_rules_name_the_files_a_folder_leaves_out() {
        let tmp = tree(&[
            (".gitignore", "build/\n"),
            ("build/a.md", ""),
            ("keep.md", ""),
        ]);
        let mut rules = Rules::default();
        rules.read(tmp.path(), tmp.path());
        let files = Files::read(tmp.path(), tmp.path(), &rules);
        let ignored: Vec<String> = files
            .git_ignored()
            .iter()
            .map(|path| path.strip_prefix(tmp.path()).unwrap().display().to_string())
            .collect();
        assert_eq!(ignored, ["build"]);
    }

    #[test]
    fn ignoring_leaves_the_files_that_were_not_named() {
        let tmp = tree(&[
            (".gitignore", "build/\n"),
            ("build/a.md", ""),
            ("keep.md", ""),
        ]);
        let mut rules = Rules::default();
        rules.read(tmp.path(), tmp.path());
        assert_eq!(folder(&tmp, &rules), [".gitignore", "keep.md"]);
    }

    #[test]
    fn the_two_steps_can_be_asked_apart() {
        let tmp = tree(&[
            (".gitignore", "*.md\n!TODOs.md\n"),
            ("a.md", ""),
            ("TODOs.md", ""),
        ]);
        let mut rules = Rules::default();
        rules.read(tmp.path(), tmp.path());
        let files = Files::read(tmp.path(), tmp.path(), &rules);
        let ignored = files.git_ignored();
        assert_eq!(ignored.len(), 1, "{ignored:?}");
        let kept = files.ignore(&ignored).found().len();
        assert_eq!(kept, 2, "the rule file and TODOs.md");
    }

    #[test]
    fn a_name_with_no_slash_matches_at_any_depth() {
        let tmp = tree(&[(".gitignore", "build\n")]);
        let rules = rules(&tmp, &[]);
        assert!(rules.ignored(tmp.path(), &tmp.path().join("build"), true));
        assert!(rules.ignored(tmp.path(), &tmp.path().join("a/b/build/x.md"), false));
        assert!(!rules.ignored(tmp.path(), &tmp.path().join("builder/x.md"), false));
    }

    #[test]
    fn an_anchored_pattern_speaks_about_its_own_folder_only() {
        let tmp = tree(&[(".gitignore", "/build\n")]);
        let rules = rules(&tmp, &[]);
        assert!(rules.ignored(tmp.path(), &tmp.path().join("build"), true));
        assert!(!rules.ignored(tmp.path(), &tmp.path().join("a/build"), true));
    }

    #[test]
    fn a_pattern_with_a_slash_in_it_is_anchored() {
        let tmp = tree(&[(".gitignore", "web/*.md\n")]);
        let rules = rules(&tmp, &[]);
        assert!(rules.ignored(tmp.path(), &tmp.path().join("web/a.md"), false));
        assert!(!rules.ignored(tmp.path(), &tmp.path().join("a/web/a.md"), false));
    }

    #[test]
    fn a_star_does_not_cross_a_slash_but_a_double_star_does() {
        let tmp = tree(&[(".gitignore", "web/**/a.md\n")]);
        let rules = rules(&tmp, &[]);
        assert!(rules.ignored(tmp.path(), &tmp.path().join("web/one/two/a.md"), false));
        assert!(rules.ignored(tmp.path(), &tmp.path().join("web/a.md"), false));
        assert!(!rules.ignored(tmp.path(), &tmp.path().join("other/a.md"), false));
    }

    #[test]
    fn a_trailing_slash_speaks_about_folders() {
        let tmp = tree(&[(".gitignore", "build/\n")]);
        let rules = rules(&tmp, &[]);
        assert!(rules.ignored(tmp.path(), &tmp.path().join("build"), true));
        assert!(!rules.ignored(tmp.path(), &tmp.path().join("build"), false));
    }

    #[test]
    fn a_negation_brings_one_name_back() {
        let tmp = tree(&[(".gitignore", "*.md\n!TODOs.md\n")]);
        let rules = rules(&tmp, &[]);
        assert!(rules.ignored(tmp.path(), &tmp.path().join("a.md"), false));
        assert!(!rules.ignored(tmp.path(), &tmp.path().join("TODOs.md"), false));
    }

    #[test]
    fn a_deeper_file_wins_over_the_one_above_it() {
        let tmp = tree(&[(".gitignore", "*.md\n"), ("sub/.gitignore", "!*.md\n")]);
        let rules = rules(&tmp, &["sub"]);
        assert!(rules.ignored(tmp.path(), &tmp.path().join("a.md"), false));
        assert!(!rules.ignored(tmp.path(), &tmp.path().join("sub/a.md"), false));
    }

    #[test]
    fn a_comment_and_a_blank_line_say_nothing() {
        let tmp = tree(&[(".gitignore", "# a note\n\nbuild\n")]);
        let rules = rules(&tmp, &[]);
        assert!(rules.ignored(tmp.path(), &tmp.path().join("build"), true));
        assert!(!rules.ignored(tmp.path(), &tmp.path().join("# a note"), false));
    }

    #[test]
    fn a_character_class_is_read_the_way_git_writes_it() {
        let tmp = tree(&[(".gitignore", "a[0-9].md\n")]);
        let rules = rules(&tmp, &[]);
        assert!(rules.ignored(tmp.path(), &tmp.path().join("a4.md"), false));
        assert!(!rules.ignored(tmp.path(), &tmp.path().join("ax.md"), false));
    }

    #[test]
    fn a_folder_with_no_gitignore_of_its_own_adds_no_rules() {
        let tmp = tree(&[(".gitignore", "build\n")]);
        let mut rules = Rules::default();
        rules.read(tmp.path(), &tmp.path().join("nope"));
        assert!(!rules.ignored(tmp.path(), &tmp.path().join("build"), true));
    }
}

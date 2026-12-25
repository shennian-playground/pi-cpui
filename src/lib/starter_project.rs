//! Translated from pi-web lib/starter-project.ts, data and all: the
//! no-project page's "Starter project" — an ordinary folder, `~/pi-cwd/starter`
//! (`DEFAULT_CWD_PARENT = "pi-cwd"`, `STARTER_DIR = "starter"`), with a few
//! files to try pi on. Nothing else in Pi Web knows about it: the guide is its
//! `AGENTS.md`, which pi reads in this folder only, so `pi` run there in a
//! terminal guides the same way. `STARTER_FILES` is the three files, text
//! exact; `starterProjectPath(home = runtimeHome())` — `path.join(home,
//! DEFAULT_CWD_PARENT, STARTER_DIR)`; `ensureStarterProject(home)` — create the
//! parent (`recursive: true`) and the folder; an `EEXIST` mkdir returns the
//! path without touching it ("the files are written only when the folder is
//! new: a folder already there is the user's, edits and deletions included,
//! and opens as it is"); any other mkdir error propagates; else each file is
//! written with `flag: "wx"` (exclusive).
//!
//! TODO(untranslated): `mkdirSync`/`writeFileSync` and `path.join` — the
//! filesystem; the texts, the folder names and the exclusive-create rule are
//! here.

pub const MODULE: &str = "lib/starter-project.ts";

/// The folder the starter project lives under: `~/pi-cwd/starter`.
pub const DEFAULT_CWD_PARENT: &str = "pi-cwd";
pub const STARTER_DIR: &str = "starter";

/// The starter project's `AGENTS.md`.
pub const AGENTS_MD: &str = r####"# Starter project

This folder is a sandbox for someone trying pi for the first time. They may not be a programmer.

## When the user greets you, says "start", or asks what you can do

Answer in the user's language, briefly:

1. What you are, in one sentence: an agent that reads and writes files and runs commands on their computer.
2. Safety, plainly: you act at once and do not ask before running a command or changing a file. You start in this folder, but a command can reach anything their account can, and files a command deletes do not go to the Trash. They can stop a run at any time.
3. Offer these tasks, one line each, and ask which one to try:
   - Clean up `sales.csv` and turn it into a web page with a chart.
   - Turn `notes.md` into a to-do list.
   - Explain what is in this folder.

## While doing a task here

- Before changing anything, say which files you will create or change.
- Keep the work inside this folder. Write new files rather than overwriting the samples, unless asked.
- Install nothing. For a chart, write one HTML file with inline SVG or plain JavaScript: no libraries, no network.
- When done, name the files you made and how to open them.
- Then suggest one next thing to try, ideally with the user's own files.

Otherwise, work as usual.
"####;

/// The starter project's `sales.csv`.
pub const SALES_CSV: &str = r####"Date,Region,Product,Units,Amount
2026-01-03,North,Notebook,12,$240.00
01/05/2026,north,Pen,40,$80
2026-01-07,South,Notebook,5,"$1,000.00"
2026-01-07,South,Notebook,5,"$1,000.00"
,,,,
2026-01-12,East ,Backpack,3,$135
Jan 15 2026,West,Pen,25,$50.00
2026-01-18,N.,Backpack,7,$315
2026-01-21,South,pen,60,120
2026-02-02,East,Notebook,,$180.00
02/04/2026,West,Backpack,4,$180
2026-02-09,north,Notebook,9,$180.00
2026-02-11,South,Backpack,2,$90
2026-02-15,East,Pen,35,$70.00
2026-02-20,West,Notebook,14,$280
"####;

/// The starter project's `notes.md`.
pub const NOTES_MD: &str = r####"# Team sync, Tuesday

Talked about the spring launch. Maria thinks the landing page still needs new screenshots, she can do it by Friday probably. Budget question is open, Tom will ask finance.

- website: fix the broken link on the pricing page (whoever has time)
- Sam mentioned the newsletter goes out on the 15th, needs a draft by the 10th!!
- nobody owns the customer survey yet

Next meeting: Thursday. Remember to book the big room. Also: order more coffee.
"####;

/// `STARTER_FILES`: the file name and content pairs, in the source's order.
pub const STARTER_FILES: [(&str, &str); 3] = [
    ("AGENTS.md", AGENTS_MD),
    ("sales.csv", SALES_CSV),
    ("notes.md", NOTES_MD),
];

/// `starterProjectPath(home)`: `~/pi-cwd/starter`.
pub fn starter_project_path(home: &str) -> String {
    if home.is_empty() {
        return format!("{DEFAULT_CWD_PARENT}/{STARTER_DIR}");
    }
    let base = home.trim_end_matches('/');
    if base.is_empty() {
        format!("/{DEFAULT_CWD_PARENT}/{STARTER_DIR}")
    } else {
        format!("{base}/{DEFAULT_CWD_PARENT}/{STARTER_DIR}")
    }
}

/// What `ensureStarterProject` found when it tried to create the folder.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StarterFolder {
    /// The folder was new: the files are written.
    Created,
    /// `EEXIST`: the folder is the user's and opens as it is.
    AlreadyThere,
}

/// `ensureStarterProject`'s rule: write the files only when the mkdir created
/// the folder; an `EEXIST` answers the path untouched; another error
/// propagates.
pub fn starter_project_should_write_files(
    mkdir_result: Result<StarterFolder, String>,
) -> Result<StarterFolder, String> {
    // `if (code === "EEXIST") return dir; throw error;` — every other error is
    // propagated unchanged.
    mkdir_result
}

/// `ensureStarterProject(home)`: the path, with the files written through
/// `write_exclusive(name, content)` when the folder is new.
pub fn ensure_starter_project(
    home: &str,
    mut mkdir_parent: impl FnMut(&str) -> Result<(), String>,
    mkdir_dir: impl FnOnce(&str) -> Result<StarterFolder, String>,
    mut write_exclusive: impl FnMut(&str, &str) -> Result<(), String>,
) -> Result<String, String> {
    let dir = starter_project_path(home);
    let parent = dir.rsplit_once('/').map(|(parent, _)| parent).unwrap_or("");
    mkdir_parent(parent)?;
    match mkdir_dir(&dir)? {
        // The files are written only when the folder is new.
        StarterFolder::AlreadyThere => return Ok(dir),
        StarterFolder::Created => {}
    }
    for (name, content) in STARTER_FILES {
        write_exclusive(&format!("{dir}/{name}"), content)?;
    }
    Ok(dir)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_folder_names_match_source() {
        assert_eq!(DEFAULT_CWD_PARENT, "pi-cwd");
        assert_eq!(STARTER_DIR, "starter");
        assert_eq!(starter_project_path("/home/me"), "/home/me/pi-cwd/starter");
        // A trailing slash on home does not double up.
        assert_eq!(starter_project_path("/home/me/"), "/home/me/pi-cwd/starter");
    }

    #[test]
    fn the_three_files_match_source() {
        assert_eq!(STARTER_FILES.len(), 3);
        assert_eq!(STARTER_FILES[0].0, "AGENTS.md");
        assert_eq!(STARTER_FILES[1].0, "sales.csv");
        assert_eq!(STARTER_FILES[2].0, "notes.md");
        assert_eq!(STARTER_FILES[0].1, AGENTS_MD);
        // The guide's shape.
        assert!(AGENTS_MD.starts_with("# Starter project\n"));
        assert!(AGENTS_MD.contains("Clean up `sales.csv` and turn it into a web page with a chart."));
        assert!(AGENTS_MD.ends_with("Otherwise, work as usual.\n"));
        // The data files' shape.
        assert!(SALES_CSV.starts_with("Date,Region,Product,Units,Amount\n"));
        assert!(SALES_CSV.ends_with("2026-02-20,West,Notebook,14,$280\n"));
        assert!(NOTES_MD.starts_with("# Team sync, Tuesday\n"));
        assert!(NOTES_MD.ends_with("Also: order more coffee.\n"));
    }

    #[test]
    fn a_new_folder_gets_the_files_written() {
        let mut written: Vec<(String, String)> = Vec::new();
        let mut parents: Vec<String> = Vec::new();
        let result = ensure_starter_project(
            "/home/me",
            |parent| {
                parents.push(parent.to_string());
                Ok(())
            },
            |dir| {
                assert_eq!(dir, "/home/me/pi-cwd/starter");
                Ok(StarterFolder::Created)
            },
            |path, content| {
                written.push((path.to_string(), content.to_string()));
                Ok(())
            },
        );
        assert!(result.is_ok());
        assert_eq!(parents, vec!["/home/me/pi-cwd".to_string()]);
        // All three files, under the folder, in order.
        assert_eq!(written.len(), 3);
        assert_eq!(written[0].0, "/home/me/pi-cwd/starter/AGENTS.md");
        assert_eq!(written[1].0, "/home/me/pi-cwd/starter/sales.csv");
        assert_eq!(written[2].0, "/home/me/pi-cwd/starter/notes.md");
    }

    #[test]
    fn an_existing_folder_is_left_untouched() {
        let result = ensure_starter_project(
            "/home/me",
            |_| Ok(()),
            |_| Ok(StarterFolder::AlreadyThere),
            |_, _| panic!("a folder already there is the user's: nothing is written"),
        );
        assert_eq!(result.unwrap(), "/home/me/pi-cwd/starter");
    }

    #[test]
    fn another_mkdir_error_propagates() {
        let result = ensure_starter_project(
            "/home/me",
            |_| Ok(()),
            |_| Err("EACCES".to_string()),
            |_, _| panic!("no files are written after a mkdir error"),
        );
        assert_eq!(result.unwrap_err(), "EACCES");
    }
}

#[cfg(test)]
mod starter_project_depth_tests {
    use super::*;

    #[test]
    fn starter_path_handles_empty_and_root_home() {
        assert_eq!(starter_project_path(""), "pi-cwd/starter");
        assert_eq!(starter_project_path("/"), "/pi-cwd/starter");
        assert_eq!(starter_project_path("///"), "/pi-cwd/starter");
        assert_eq!(starter_project_path("/home/me//"), "/home/me/pi-cwd/starter");
    }

    #[test]
    fn mkdir_errors_propagate_and_eexist_does_not_write() {
        assert_eq!(
            starter_project_should_write_files(Err("EACCES: nope".into())),
            Err("EACCES: nope".to_string())
        );
        assert_eq!(
            starter_project_should_write_files(Ok(StarterFolder::AlreadyThere)),
            Ok(StarterFolder::AlreadyThere)
        );
        assert_eq!(
            starter_project_should_write_files(Ok(StarterFolder::Created)),
            Ok(StarterFolder::Created)
        );
        // A parent mkdir error stops before creating the folder or writing.
        let result = ensure_starter_project(
            "/home/me",
            |_| Err("parent denied".into()),
            |_| panic!("mkdir dir must not run when parent fails"),
            |_, _| panic!("writes must not run when parent fails"),
        );
        assert_eq!(result, Err("parent denied".to_string()));
    }

    #[test]
    fn a_write_failure_propagates_and_stops_following_writes() {
        let mut written = 0;
        let result = ensure_starter_project(
            "/home/me",
            |_| Ok(()),
            |_| Ok(StarterFolder::Created),
            |path, _| {
                written += 1;
                if path.ends_with("sales.csv") {
                    Err("ENOSPC".into())
                } else {
                    Ok(())
                }
            },
        );
        assert_eq!(result, Err("ENOSPC".to_string()));
        assert_eq!(written, 2);
    }

    #[test]
    fn the_file_table_order_and_contents_are_non_empty() {
        assert_eq!(
            STARTER_FILES.iter().map(|(name, _)| *name).collect::<Vec<_>>(),
            vec!["AGENTS.md", "sales.csv", "notes.md"]
        );
        assert!(STARTER_FILES.iter().all(|(_, content)| !content.is_empty()));
        // Tips mentioned by the guide are the actual sample files.
        assert!(AGENTS_MD.contains("`notes.md`"));
        assert!(STARTER_FILES
            .iter()
            .all(|(name, _)| AGENTS_MD.contains(name) || *name == "AGENTS.md"));
    }
}

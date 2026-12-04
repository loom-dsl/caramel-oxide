// Copyright (c) 2026 Petar Djukic. All rights reserved.
// SPDX-License-Identifier: MIT

//! The list of the repositories whose words run on caramel-oxide
//! (st042-the-repositories-move).

use std::collections::BTreeSet;
use std::fmt::{self, Display, Formatter};
use std::fs;
use std::io;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::json;
use crate::repository::Repository;

/// The only one on the list where there is none, as the first one that moved.
const FIRST: &str = "mesh-intelligence/tpm";

/// The repositories on the list. Its file holds one array of their names in JSON.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Repositories(BTreeSet<Repository>);

impl Repositories {
    /// Returns the list that no repository is on.
    #[must_use]
    pub fn none() -> Self {
        Self(BTreeSet::new())
    }

    /// Reads the list in the file at `path`. Where there is no such file,
    /// mesh-intelligence/tpm is on it alone.
    ///
    /// # Errors
    ///
    /// Returns an error that names the file when it cannot be read or holds no list.
    pub fn read(path: &Path) -> io::Result<Self> {
        let read = match fs::read(path) {
            Ok(text) => serde_json::from_slice(&text).map_err(io::Error::from),
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                let first = FIRST.parse().map_err(io::Error::other)?;
                Ok(Self(BTreeSet::from([first])))
            }
            Err(error) => Err(error),
        };
        read.map_err(|error| {
            let path = path.display();
            let unread = format!("cannot read the list of the repositories, {path}: {error}");
            io::Error::new(error.kind(), unread)
        })
    }

    /// Writes the list to the file at `path`. A start that reads it meanwhile has
    /// the list before or this one, and never a part.
    ///
    /// # Errors
    ///
    /// Returns an error when the file cannot be written.
    pub fn write(&self, path: &Path) -> io::Result<()> {
        json::write(path, self)
    }

    /// Whether `repository` is on the list.
    #[must_use]
    pub fn contains(&self, repository: &Repository) -> bool {
        self.0.contains(repository)
    }

    /// Puts `repository` on the list, and returns whether it was not on it.
    pub fn insert(&mut self, repository: Repository) -> bool {
        self.0.insert(repository)
    }

    /// Takes `repository` off the list, and returns whether it was on it.
    pub fn remove(&mut self, repository: &Repository) -> bool {
        self.0.remove(repository)
    }
}

impl Display for Repositories {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        if self.0.is_empty() {
            return f.write_str("no repository");
        }
        let names: Vec<String> = self.0.iter().map(Repository::to_string).collect();
        f.write_str(&names.join(", "))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_list_is_read_as_it_was_written() {
        let dir = tempfile::tempdir().expect("a directory");
        let path = dir.path().join("repositories.json");
        let mut list = Repositories::read(&path).expect("there is no list");
        assert_eq!(list.to_string(), "mesh-intelligence/tpm");
        let another: Repository = "a/b".parse().expect("a repository");
        assert!(!list.contains(&another));
        assert!(list.insert(another.clone()) && !list.insert(another.clone()));
        list.write(&path).expect("it is written");
        let text = fs::read_to_string(&path).expect("it is there");
        assert_eq!(text, "[\n  \"a/b\",\n  \"mesh-intelligence/tpm\"\n]\n");
        assert_eq!(Repositories::read(&path).expect("it is read"), list);
        assert!(list.remove(&another) && !list.remove(&another));

        Repositories::none().write(&path).expect("it is written");
        let none = Repositories::read(&path).expect("an empty list is one");
        assert_eq!(none, Repositories::none());
        assert_eq!(none.to_string(), "no repository");
        let files = fs::read_dir(dir.path()).expect("the directory").count();
        assert_eq!(files, 1, "nothing is left beside it");
    }

    #[test]
    fn a_file_that_holds_no_list_is_named() {
        let dir = tempfile::tempdir().expect("a directory");
        let path = dir.path().join("repositories.json");
        for text in ["", "[", "{}", "[\"tpm\"]", "[\"a/b\"] []", "a/b\n"] {
            fs::write(&path, text).expect("it is written");
            let error = Repositories::read(&path).expect_err(text).to_string();
            let want = format!(
                "cannot read the list of the repositories, {}: ",
                path.display()
            );
            assert!(error.starts_with(&want), "{error}");
        }
        fs::write(&path, "[\"A/B\"]").expect("a person writes it");
        assert_eq!(
            Repositories::read(&path).expect("a list").to_string(),
            "a/b"
        );
    }
}

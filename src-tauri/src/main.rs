//! Back end of the Simple Disk Analyzer.
//!
//! The front end calls two commands through Tauri:
//!
//! * `my_custom_command` scans a directory and returns it as a JSON tree.
//! * `delete` removes a file, or a directory with everything in it.
//!
//! The scan is held in an `indextree` arena. Every file and directory is one
//! node, and `serde_indextree` turns the arena into nested JSON.

// Some of the imports below are not used by the current code.
#![allow(unused)]

use chrono::{NaiveDate, NaiveDateTime};
use clap::{App, Arg};
use indextree::{Arena, NodeId};
use serde::{Deserialize, Serialize};
use serde_indextree::Node;
use serde_json::{to_string, to_string_pretty};
use std::fs::metadata;
use std::{
    fs::{self},
    io::{Error, ErrorKind},
    path::Path,
};

use glob::glob;
use std::fs::symlink_metadata;
use std::os::unix::fs::MetadataExt; // uid(), size(), atime() and mtime(), Unix only
use walkdir::{DirEntry, WalkDir};

// -----------------------------------------------------------------------------
// Data model
// -----------------------------------------------------------------------------

/// One file or directory of the scanned tree.
///
/// The field names are also the JSON keys that the front end reads.
#[derive(Serialize, Deserialize, Clone, Debug)]
struct PathNode {
    /// File or directory name. For the root, the path that was asked for.
    name: String,
    /// Size of the entry itself in bytes. A directory does not include its contents.
    value: i128,
    /// Path that starts with the path that was asked for.
    relative_path: String,
    /// Path joined onto the working directory of the app. `delete` receives this one.
    absolute_path: String,
    /// Numeric ID of the owner.
    UserID: u32,
    /// Last access time.
    actime: NaiveDateTime,
    /// Last modification time.
    modtime: NaiveDateTime,
    /// File or directory.
    node_type: NodeType,
}

/// Kind of a [`PathNode`].
#[derive(Serialize, Deserialize, Clone, Debug)]
enum NodeType {
    File,
    Directory,
}

// -----------------------------------------------------------------------------
// Commands for the front end
// -----------------------------------------------------------------------------

/// Scans the directory `invokeMessage` and returns the whole tree as JSON.
///
/// Panics if the path does not exist or cannot be read.
#[tauri::command]
fn my_custom_command(invokeMessage: String) -> String {
    let directory_path = invokeMessage;
    let root_path = Path::new(&directory_path);

    // `push` replaces the working directory when `root_path` is absolute already.
    let mut absolute_path = (std::env::current_dir()).unwrap();
    absolute_path.push(root_path);

    let arena = &mut Arena::new();

    // The root node stands for the directory that the user asked for.
    let root_node = arena.new_node(PathNode {
        name: directory_path.to_string(),
        relative_path: directory_path.to_string(),
        absolute_path: absolute_path.display().to_string(),
        UserID: (root_path.metadata().unwrap().uid()),
        value: i128::from(root_path.metadata().unwrap().size()),
        actime: NaiveDateTime::from_timestamp_opt(root_path.metadata().unwrap().atime(), 0)
            .unwrap(),
        modtime: NaiveDateTime::from_timestamp_opt(root_path.metadata().unwrap().mtime(), 0)
            .unwrap(),
        node_type: NodeType::Directory,
    });

    // Hang everything below the root into the arena, then turn it into nested JSON.
    traverse(&directory_path, arena, root_node);
    let deserialze = serde_json::to_string_pretty(&Node::new(root_node, arena));
    return deserialze.unwrap();
}

/// Registers both commands and opens the window described in `tauri.conf.json`.
fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![my_custom_command, delete])
        .run(tauri::generate_context!())
        .expect("failed to run app");
}

// -----------------------------------------------------------------------------
// Scan
// -----------------------------------------------------------------------------

/// Adds everything inside `path` to `arena` as children of `parent`, depth first.
fn traverse(path: &str, arena: &mut Arena<PathNode>, parent: NodeId) -> Result<(), Error> {
    let dir_listing = get_directory_listing(path);
    for entry in dir_listing {
        let temp_path = Path::new(entry.as_str());
        let mut absolute_path = std::env::current_dir()?;
        absolute_path.push(temp_path);

        // `is_dir` follows symbolic links, so a link to a directory is scanned too.
        if temp_path.is_dir() {
            let dir_object = arena.new_node(PathNode {
                name: String::from(temp_path.file_name().unwrap().to_str().unwrap()),
                relative_path: String::from(entry.as_str()),
                absolute_path: absolute_path.display().to_string(),
                UserID: (temp_path.metadata().unwrap().uid()),
                value: i128::from(temp_path.metadata().unwrap().size()),
                actime: NaiveDateTime::from_timestamp_opt(temp_path.metadata().unwrap().atime(), 0)
                    .unwrap(),
                modtime: NaiveDateTime::from_timestamp_opt(
                    temp_path.metadata().unwrap().mtime(),
                    0,
                )
                .unwrap(),
                node_type: NodeType::Directory,
            });

            // Attach the directory first, then go down into it.
            parent.append(dir_object, arena);
            traverse(entry.as_str(), arena, dir_object)?;
        } else {
            // Anything that is not a directory counts as a file and ends the branch.
            let file_object = arena.new_node(PathNode {
                name: String::from(temp_path.file_name().unwrap().to_str().unwrap()),
                relative_path: String::from(entry.as_str()),
                absolute_path: absolute_path.display().to_string(),
                UserID: (temp_path.metadata().unwrap().uid()),
                value: i128::from(temp_path.metadata().unwrap().size()),
                actime: NaiveDateTime::from_timestamp_opt(temp_path.metadata().unwrap().atime(), 0)
                    .unwrap(),
                modtime: NaiveDateTime::from_timestamp_opt(
                    temp_path.metadata().unwrap().mtime(),
                    0,
                )
                .unwrap(),
                node_type: NodeType::File,
            });

            parent.append(file_object, arena);
        }
    }

    Ok(())
}

// -----------------------------------------------------------------------------
// File system helpers
// -----------------------------------------------------------------------------

/// Deletes `path` for good: no confirmation, no trash.
///
/// A directory goes together with everything inside it.
#[tauri::command]
fn delete(path: String) {
    let temp = path.clone();
    let md = metadata(temp).unwrap();

    if (md.is_file()) {
        fs::remove_file(path).expect("File delete failed");
        println!("File deleted successfully!");
    } else {
        fs::remove_dir_all(path).expect("Error removing directory");
        println!("Directory removed successfully!");
    }
}

/// Returns the paths of all direct entries of `directory_path`.
fn get_directory_listing(directory_path: &str) -> Vec<String> {
    fs::read_dir(directory_path)
        .unwrap()
        .map(|x| x.unwrap().path().to_str().unwrap().to_string())
        .collect()
}

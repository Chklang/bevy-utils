use bevy::prelude::Resource;
use core::slice::Iter;
use thiserror::Error;

/// Resource holding the virtual file hierarchy parsed from the manifest.
#[derive(Resource, Debug)]
pub struct AssetFiles {
    root: AssetDirectory,
}

impl AssetFiles {
    pub(super) fn new() -> Self {
        Self {
            root: AssetDirectory {
                name: ".".to_owned(),
                entries: Vec::new(),
            },
        }
    }

    pub(super) fn root_mut(&mut self) -> &mut AssetDirectory {
        &mut self.root
    }

    /// Lists all entries inside the directory at `path_to`.
    ///
    /// Pass `""` or `"."` to list the root directory, or a slash-separated path
    /// such as `"textures/characters"`.
    pub fn list_dir(&self, path_to: &str) -> Result<&[AssetFileType], ListDirError> {
        if path_to.is_empty() || path_to == "." {
            return Ok(&self.root.entries);
        }

        let mut current_entry_path = Vec::new();
        let mut parent = &self.root;

        for part in path_to.split('/') {
            if part.is_empty() {
                continue;
            }
            current_entry_path.push(part);

            let found = parent.entries.iter().find_map(|entry| match entry {
                AssetFileType::Directory(dir) if dir.name == part => Some(Ok(dir)),
                AssetFileType::File(file) if file.name == part => Some(Err(
                    ListDirError::FileIsNotDirectory(current_entry_path.join("/")),
                )),
                _ => None,
            });

            match found {
                None => return Err(ListDirError::FileIsNotFound(current_entry_path.join("/"))),
                Some(Err(err)) => return Err(err),
                Some(Ok(dir)) => parent = dir,
            }
        }

        Ok(&parent.entries)
    }

    pub fn filter_files_recursively(
        &self,
        from: &str,
        filter_callback: impl Fn(&str) -> bool,
    ) -> Result<Vec<String>, ListDirError> {
        let mut results = Vec::new();
        AssetFiles::_filter_files_recursively(
            self.list_dir(from)?.iter(),
            &filter_callback,
            &mut results,
        );
        Ok(results)
    }

    fn _filter_files_recursively(
        from: Iter<'_, AssetFileType>,
        filter_callback: &impl Fn(&str) -> bool,
        results: &mut Vec<String>,
    ) {
        from.for_each(|entry| match entry {
            AssetFileType::Directory(d) => {
                AssetFiles::_filter_files_recursively(d.entries().iter(), filter_callback, results)
            }
            AssetFileType::File(file) => {
                if filter_callback(file.name()) {
                    results.push(file.name().to_owned())
                }
            }
        });
    }
}

/// Represents either a file or a subdirectory within an [`AssetDirectory`].
#[derive(Clone, Debug)]
pub enum AssetFileType {
    File(AssetFile),
    Directory(AssetDirectory),
}

/// A virtual directory node containing files and subdirectories.
#[derive(Clone, Debug)]
pub struct AssetDirectory {
    name: String,
    entries: Vec<AssetFileType>,
}

impl AssetDirectory {
    /// Returns the directory name.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Returns a slice of all entries inside this directory.
    pub fn entries(&self) -> &[AssetFileType] {
        &self.entries
    }

    /// Retrieves the subdirectory matching `name`, or creates it if missing.
    pub(super) fn get_or_create_dir(&mut self, name: &str) -> &mut AssetDirectory {
        let index = self
            .entries
            .iter()
            .position(|e| matches!(e, AssetFileType::Directory(d) if d.name == name))
            .unwrap_or_else(|| {
                self.entries.push(AssetFileType::Directory(AssetDirectory {
                    name: name.to_owned(),
                    entries: Vec::new(),
                }));
                self.entries.len() - 1
            });

        match &mut self.entries[index] {
            AssetFileType::Directory(dir) => dir,
            AssetFileType::File(_) => unreachable!(),
        }
    }

    /// Appends a file entry to this directory.
    pub(super) fn push_file(&mut self, file: AssetFile) {
        self.entries.push(AssetFileType::File(file));
    }

    /// Get all files which match with a filter callback
    pub fn filter_files_recursively(&self, filter_callback: impl Fn(&str) -> bool) -> Vec<String> {
        let mut results = Vec::new();
        AssetFiles::_filter_files_recursively(
            self.entries().iter(),
            &filter_callback,
            &mut results,
        );
        results
    }
}

/// Metadata for a single file listed in the manifest.
#[derive(Clone, Debug)]
pub struct AssetFile {
    name: String,
    size: u64,
}

impl AssetFile {
    pub(super) fn new(name: String, size: u64) -> Self {
        Self { name, size }
    }

    /// Returns the file name (including extension).
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Returns the file size in bytes.
    pub fn size(&self) -> u64 {
        self.size
    }
}

/// Errors returned when querying a path in [`AssetFiles`].
#[derive(Error, Debug, PartialEq, Eq)]
pub enum ListDirError {
    #[error("Path '{0}' points to a file, not a directory")]
    FileIsNotDirectory(String),
    #[error("Path '{0}' was not found in the manifest")]
    FileIsNotFound(String),
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setup_mock_assets() -> AssetFiles {
        let root = AssetDirectory {
            name: ".".to_owned(),
            entries: vec![
                AssetFileType::Directory(AssetDirectory {
                    name: "folder1".to_owned(),
                    entries: vec![
                        AssetFileType::Directory(AssetDirectory {
                            name: "folder2".to_owned(),
                            entries: vec![AssetFileType::File(AssetFile {
                                name: "file1.txt".to_owned(),
                                size: 100,
                            })],
                        }),
                        AssetFileType::File(AssetFile {
                            name: "file2.txt".to_owned(),
                            size: 100,
                        }),
                    ],
                }),
                AssetFileType::File(AssetFile {
                    name: "file0.txt".to_owned(),
                    size: 50,
                }),
            ],
        };
        AssetFiles { root }
    }

    #[test]
    fn test_list_dir_root() {
        let assets = setup_mock_assets();
        assert_eq!(assets.list_dir("").unwrap().len(), 2);
        assert_eq!(assets.list_dir(".").unwrap().len(), 2);
    }

    #[test]
    fn test_list_dir_success_single_level() {
        let assets = setup_mock_assets();
        let result = assets.list_dir("folder1").unwrap();
        assert_eq!(result.len(), 2);

        match &result[0] {
            AssetFileType::Directory(dir) => assert_eq!(dir.name(), "folder2"),
            _ => panic!("Expected Directory"),
        }
        match &result[1] {
            AssetFileType::File(file) => assert_eq!(file.name(), "file2.txt"),
            _ => panic!("Expected File"),
        }
    }

    #[test]
    fn test_list_dir_success_nested() {
        let assets = setup_mock_assets();
        let result = assets.list_dir("folder1/folder2").unwrap();
        assert_eq!(result.len(), 1);

        match &result[0] {
            AssetFileType::File(file) => assert_eq!(file.name(), "file1.txt"),
            _ => panic!("Expected File"),
        }
    }

    #[test]
    fn test_list_dir_error_not_found() {
        let assets = setup_mock_assets();
        let result = assets.list_dir("non_existent");
        assert_eq!(
            result.unwrap_err(),
            ListDirError::FileIsNotFound("non_existent".to_owned())
        );
    }

    #[test]
    fn test_list_dir_error_file_is_not_directory() {
        let assets = setup_mock_assets();
        let result = assets.list_dir("file0.txt");
        assert_eq!(
            result.unwrap_err(),
            ListDirError::FileIsNotDirectory("file0.txt".to_owned())
        );
    }
}

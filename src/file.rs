use std::collections::HashMap;

use wasm_bindgen::JsError;

/// Make typing the type for map faster
type TMap = HashMap<String, File>;


/// Store the type of the file
#[derive(Clone)]
pub enum FileType {
	/// A file
	#[allow(unused)]
	Str(String),

	/// A directory
	Map(TMap),
}

/// Stores all the files
#[derive(Clone)]
pub struct File {
	/// What is in this file system
	pub content: FileType,
}
impl Default for File {
	fn default() -> Self {
			Self { content: FileType::Map(HashMap::new()) }
	}
}
impl File {
	/// Create a new file
	///
	/// # Arguments
	///
	/// * `content` - the file state we're starting
	///
	/// # Returns
	///
	/// `Self` - the new [File]
	pub fn new(content: FileType) -> Self {
		Self { content }
	}

	/// Make a new file
	///
	/// # Arguments
	///
	/// * `&mut self` - the place where we're making the new file
	/// * `name` - the name of the file
	/// * `item` - the item we're writing
	///
	/// # Returns
	///
	/// `Result<(), JsError>` return () if nothing goes wrong, else return JsError
	pub fn mk(&mut self, name: &str, item: File) -> Result<(), JsError> {
		match &mut self.content {
			FileType::Str(_) => Err(JsError::new(&format!("{} is a string, not a File", name))),
			FileType::Map(map) => {
				if map.get(name).is_some() {
					Err(JsError::new(&format!("mk don't allow rewriting and {} already exist", name)))
				} else {
					map.insert(name.to_string(), item);
					Ok(())
				}
			}
		}
	}

	/// Change an existing file
	///
	/// # Arguments
	///
	/// * `&mut self` - the place where we're changing the file
	/// * `name` - the name of the file
	/// * `item` - the item we're writing
	///
	/// # Returns
	///
	/// `Result<(), JsError>` return () if nothing goes wrong, else return JsError
	#[allow(unused)]
	pub fn ch(&mut self, name: &str, item: File) -> Result<(), JsError> {
		match &mut self.content {
			FileType::Str(_) => Err(JsError::new(&format!("{} is a string, not a File", name))),
			FileType::Map(map) => {
				if map.get(name).is_none() {
					Err(JsError::new(&format!("ch don't making new and {} don't exist", name)))
				} else {
					map.insert(name.to_string(), item);
					Ok(())
				}
			}
		}
	}

	/// Replace `self` with item
	///
	/// # Arguments
	///
	/// * `&mut self` - the thing we're replacing
	/// * `item` - the thing that we use to replace
	#[allow(unused)]
	pub fn replace(&mut self, item: File) {
		self.content = item.content;
	}

	/// Remove a branch
	///
	/// # Arguments
	///
	/// * `&mut self` - the place where we're removing the file
	/// * `name` - the index to the file
	///
	/// # Returns
	///
	/// `Result<Option<Box<TMap>>, JsError>` - `Option<File>` when removing is successful,
	/// `JsError` when it isn't
	#[allow(unused)]
	fn rm(&mut self, name: &str) -> Result<Option<File>, JsError> {
		match &mut self.content {
			FileType::Str(_) => Err(JsError::new(&format!("{} is a string, not a File", name))),
			FileType::Map(map) => {
				Ok(map.remove(name))
			}
		}
	}

	/// Get a file
	///
	/// # Arguments
	///
	/// * `&self` - the place where the file we're getting from lives
	/// * `name` - the index to the file
	///
	/// # Returns
	///
	/// `Result<Option<Box<TMap>>, JsError>` - `Option<File>` when removing is successful,
	/// `JsError` when it isn't
	pub fn get(&mut self, name: &str) -> Result<Option<File>, JsError> {
		match &mut self.content {
			FileType::Str(_) => Err(JsError::new(&format!("{} is a string, not a File", name))),
			FileType::Map(map) => {
				Ok( if name.is_empty() {
					Some(self.clone())
				} else {
					map.get(name).cloned()
				} )
			}
		}
	}

	/// Get a directory
	///
	/// # Arguments
	///
	/// * `&self` - the place where the directory we're getting from lives
	/// * `dir` - the directory we're finding
	///
	/// # Returns
	///
	/// `Result<File, JsError>` - `File` if it finds it, if it can't find it, JsError
	pub fn get_dir(&self, dir: &str) -> Result<File, JsError> {
		dir.split('\\')
			.filter(|s: &&str| -> bool { !s.is_empty() })
			.try_fold(self.clone(), |mut local: File, file: &str| -> Result<File, JsError> {
				local
					.get(file)?
					.ok_or_else(|| -> JsError { JsError::new("Cannot unwrap None") })
			})
	}
}

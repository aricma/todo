use aricma_todo_lib::model::Collection;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Row {
    File(usize),
    Collection(Collection),
}

impl Row {
    pub fn file(&self) -> Option<usize> {
        match self {
            Self::File(index) => Some(*index),
            Self::Collection(_) => None,
        }
    }

    pub fn collection(&self) -> Option<&Collection> {
        match self {
            Self::Collection(collection) => Some(collection),
            Self::File(_) => None,
        }
    }
}

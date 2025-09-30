#[derive(Clone, Debug)]
pub struct Todo {
    pub id: usize,
    pub text: String,
    pub done: bool,
}

impl Todo {
    pub fn new(id: usize, text: String) -> Self {
        Self {
            id,
            text,
            done: false,
        }
    }
}



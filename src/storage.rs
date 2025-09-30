use rusqlite::{params, Connection};

use crate::todo::Todo;

pub struct Storage {
    pub db: Connection,
}

impl Storage {
    pub fn new(path: &str) -> Self {
        let db = Connection::open(path).expect("failed to open database");
        db.execute(
            "CREATE TABLE IF NOT EXISTS todos (
                 id INTEGER PRIMARY KEY AUTOINCREMENT,
                 text TEXT NOT NULL,
                 done BOOLEAN DEFAULT false
            )",
            [],
        )
        .expect("failed to create todos table");

        Self { db }
    }

    pub fn fetch_todos(&self) -> Vec<Todo> {
        fn map_row_to_todo(row: &rusqlite::Row) -> rusqlite::Result<Todo> {
            let id: i64 = row.get(0)?;
            let text: String = row.get(1)?;
            let done_value: bool = row.get(2)?;
            let mut todo = Todo::new(id as usize, text);
            todo.done = done_value;
            Ok(todo)
        }

        let mut statement = self
            .db
            .prepare("SELECT id, text, done FROM todos ORDER BY done ASC, id ASC")
            .expect("failed to prepare select");

        statement
            .query_map([], map_row_to_todo)
            .expect("failed to iterate rows")
            .map(|result| result.expect("row error"))
            .collect()
    }

    pub fn insert_todo(&self, text: &str) -> usize {
        self.db
            .execute(
                "INSERT INTO todos (text, done) VALUES (?1, ?2)",
                params![text, false],
            )
            .expect("failed to insert todo");
        self.db.last_insert_rowid() as usize
    }

    pub fn update_todo_done(&self, todo_id: usize, new_done_state: bool) {
        self.db
            .execute(
                "UPDATE todos SET done = ?1 WHERE id = ?2",
                params![new_done_state, todo_id as i64],
            )
            .expect("Failed to update todo in database");
    }

    pub fn delete_todo(&self, todo_id: usize) {
        self.db
            .execute("DELETE FROM todos WHERE id = ?1", params![todo_id as i64])
            .expect("Failed to delete todo");
    }
}



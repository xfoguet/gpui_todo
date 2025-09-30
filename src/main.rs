use gpui::{
    App, Application, Bounds, Context, FocusHandle, Focusable, KeyDownEvent, MouseButton,
    MouseUpEvent, Window, WindowBounds, WindowOptions, actions, div, prelude::*, px, rgb, size,
};
use rusqlite::{Connection, params};

actions!(todo, [AddTodo, Backspace, ClearInput]);

#[derive(Clone, Debug)]
struct Todo {
    id: usize,
    text: String,
    done: bool,
}

impl Todo {
    fn new(id: usize, text: String) -> Self {
        Self {
            id,
            text,
            done: false,
        }
    }
}

struct TodoApp {
    todos: Vec<Todo>,
    input_text: String,
    focus_handle: FocusHandle,
    input_focused: bool,
    caret_visible: bool,
    storage: Storage,
}

// Storage encapsulates all database access
struct Storage {
    db: Connection,
}

impl Storage {
    fn new(path: &str) -> Self {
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

    fn fetch_todos(&self) -> Vec<Todo> {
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

    fn insert_todo(&self, text: &str) -> usize {
        self.db
            .execute(
                "INSERT INTO todos (text, done) VALUES (?1, ?2)",
                params![text, false],
            )
            .expect("failed to insert todo");
        self.db.last_insert_rowid() as usize
    }

    fn update_todo_done(&self, todo_id: usize, new_done_state: bool) {
        self.db
            .execute(
                "UPDATE todos SET done = ?1 WHERE id = ?2",
                params![new_done_state, todo_id as i64],
            )
            .expect("Failed to update todo in database");
    }

    fn delete_todo(&self, todo_id: usize) {
        self.db
            .execute("DELETE FROM todos WHERE id = ?1", params![todo_id as i64])
            .expect("Failed to delete todo");
    }
}

impl TodoApp {
    fn new(cx: &mut Context<Self>) -> Self {
        // Initialize storage (opens DB and ensures schema)
        let storage = Storage::new("todos.db");

        let mut todos = storage.fetch_todos();

        todos.sort_by_key(|t| (t.done, t.id));

        Self {
            todos,
            input_text: String::new(),
            focus_handle: cx.focus_handle(),
            input_focused: false,
            caret_visible: false, // Todo: used for caret blinking effect
            storage,
        }
    }

    fn sort_todos(&mut self) {
        self.todos.sort_by_key(|t| (t.done, t.id));
    }

    fn add_todo(&mut self, _: &AddTodo, _: &mut Window, cx: &mut Context<Self>) {
        let text = self.input_text.trim().to_string();
        if text.is_empty() {
            return;
        }

        let new_todo_id = self.storage.insert_todo(&text);
        let new_todo = Todo::new(new_todo_id, text);
        self.todos.push(new_todo);

        self.input_text.clear();
        self.sort_todos();
        cx.notify();
    }

    // removed: insert_todo now handled by Storage

    fn backspace(&mut self, _: &Backspace, _: &mut Window, cx: &mut Context<Self>) {
        if !self.input_text.is_empty() {
            self.input_text.pop();
            cx.notify();
        }
    }

    fn clear_input(&mut self, _: &ClearInput, _: &mut Window, cx: &mut Context<Self>) {
        self.input_text.clear();
        cx.notify();
    }

    fn on_add_click(&mut self, _: &MouseUpEvent, _: &mut Window, cx: &mut Context<Self>) {
        if !self.input_text.trim().is_empty() {
            let text = self.input_text.trim().to_string();
            let inserted_id = self.storage.insert_todo(&text);
            let todo = Todo::new(inserted_id, text);
            self.todos.push(todo);
            self.input_text.clear();
            self.finalize_action(cx);
        }
    }
    fn toggle_done(&mut self, todo_id: usize, cx: &mut Context<Self>) {
        if let Some(pos) = self.todos.iter().position(|t| t.id == todo_id) {
            let new_done_state = {
                let todo = &mut self.todos[pos];
                todo.done = !todo.done;
                todo.done
            };
            self.storage.update_todo_done(todo_id, new_done_state);
            self.finalize_action(cx);
        }
    }

    fn delete_todo(&mut self, todo_id: usize, cx: &mut Context<Self>) {
        self.storage.delete_todo(todo_id);
        self.todos.retain(|todo| todo.id != todo_id);
        self.finalize_action(cx);
    }

    fn finalize_action(&mut self, cx: &mut Context<Self>) {
        self.sort_todos();
        cx.notify();
    }
}

impl Focusable for TodoApp {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl Render for TodoApp {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap_4()
            .bg(rgb(0x1a1a1a))
            .size_full()
            .p_6()
            .track_focus(&self.focus_handle(cx))
            .on_action(cx.listener(Self::add_todo))
            .on_action(cx.listener(Self::backspace))
            .on_action(cx.listener(Self::clear_input))
            // Handle regular character input
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, _, cx| {
                if let Some(key_char) = &event.keystroke.key_char {
                    if key_char.len() == 1 && !event.keystroke.modifiers.control {
                        this.input_text.push_str(key_char);
                        cx.notify();
                    }
                }
            }))
            .child(
                div()
                    .text_3xl()
                    .text_color(rgb(0xe0e0e0))
                    .mb_4()
                    .child("📝 Simple Todo App"),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .gap_3()
                    .child(
                        div()
                            .flex()
                            .flex_1()
                            .bg(rgb(0x2a2a2a))
                            .border_1()
                            .border_color(rgb(0x444444))
                            .rounded_lg()
                            .px_4()
                            .py_3()
                            .text_color(rgb(0xe0e0e0))
                            .on_mouse_up(
                                MouseButton::Left,
                                cx.listener(|this, _e, _w, cx| {
                                    this.input_focused = true;
                                    cx.notify();
                                }),
                            )
                            .child(if self.input_text.is_empty() && !self.input_focused {
                                div().text_color(rgb(0x888888)).child("Type a new todo...")
                            } else if self.input_focused {
                                div()
                                    .flex()
                                    .flex_row()
                                    .gap_0()
                                    .child(self.input_text.clone())
                                    .child(if self.caret_visible {
                                        div().text_color(rgb(0xffffff)).child("|")
                                    } else {
                                        div().child("")
                                    })
                            } else {
                                div().child(self.input_text.clone())
                            }),
                    )
                    .child(
                        div()
                            .bg(rgb(0x4a9eff))
                            .hover(|style| style.bg(rgb(0x357abd)).cursor_pointer())
                            .border_1()
                            .border_color(rgb(0x357abd))
                            .rounded_lg()
                            .px_6()
                            .py_3()
                            .text_color(rgb(0xffffff))
                            .child("Add")
                            .on_mouse_up(MouseButton::Left, cx.listener(Self::on_add_click)),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .children(self.todos.iter().map(|todo| {
                        let todo_id = todo.id;
                        let todo_done = todo.done;

                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .bg(rgb(0x2a2a2a))
                            .border_1()
                            .border_color(rgb(0x444444))
                            .rounded_lg()
                            .p_4()
                            .hover(|style| style.bg(rgb(0x333333)))
                            .child(if todo_done {
                                div()
                                    .flex_1()
                                    .text_color(rgb(0xaaaaaa))
                                    .child(format!("{}", todo.text))
                            } else {
                                div()
                                    .flex_1()
                                    .text_color(rgb(0xe0e0e0))
                                    .child(todo.text.clone())
                            })
                            .child(if todo_done {
                                div()
                                    .bg(rgb(0x8b9c5a))
                                    .hover(|style| style.bg(rgb(0x7a8a4f)).cursor_pointer())
                                    .border_1()
                                    .border_color(rgb(0x6f7d47))
                                    .rounded_lg()
                                    .px_3()
                                    .py_2()
                                    .text_color(rgb(0xffffff))
                                    .text_xs()
                                    .child("↺")
                                    .on_mouse_up(
                                        MouseButton::Left,
                                        cx.listener(move |this, _e, _w, cx| {
                                            this.toggle_done(todo_id, cx);
                                        }),
                                    )
                            } else {
                                div()
                                    .bg(rgb(0x4aa36b))
                                    .hover(|style| style.bg(rgb(0x3a8255)).cursor_pointer())
                                    .border_1()
                                    .border_color(rgb(0x3f8d5c))
                                    .rounded_lg()
                                    .px_3()
                                    .py_2()
                                    .text_color(rgb(0xffffff))
                                    .text_xs()
                                    .child("✓")
                                    .on_mouse_up(
                                        MouseButton::Left,
                                        cx.listener(move |this, _e, _w, cx| {
                                            this.toggle_done(todo_id, cx);
                                        }),
                                    )
                            })
                            .child(
                                div()
                                    .bg(rgb(0x7c4a4a))
                                    .hover(|style| style.bg(rgb(0x9c5a5a)).cursor_pointer())
                                    .border_1()
                                    .border_color(rgb(0x944444))
                                    .rounded_lg()
                                    .px_3()
                                    .py_2()
                                    .text_color(rgb(0xffffff))
                                    .text_xs()
                                    .child("🗑")
                                    .on_mouse_up(
                                        MouseButton::Left,
                                        cx.listener(move |this, _e, _w, cx| {
                                            this.delete_todo(todo_id, cx);
                                        }),
                                    ),
                            )
                    }))
                    .when(self.todos.is_empty(), |container| {
                        container.child(
                            div()
                                .text_center()
                                .text_color(rgb(0x888888))
                                .py_8()
                                .child("No todos yet. Start typing and press Enter!"),
                        )
                    }),
            )
    }
}

fn main() {
    Application::new().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(500.), px(600.)), cx);

        cx.bind_keys([
            gpui::KeyBinding::new("enter", AddTodo, None),
            gpui::KeyBinding::new("backspace", Backspace, None),
            gpui::KeyBinding::new("escape", ClearInput, None),
        ]);

        let window = cx
            .open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    ..Default::default()
                },
                |_, cx| cx.new(|cx| TodoApp::new(cx)),
            )
            .unwrap();

        window
            .update(cx, |view, window, cx| {
                window.focus(&view.focus_handle(cx));
                cx.activate(true);
            })
            .unwrap();
    });
}

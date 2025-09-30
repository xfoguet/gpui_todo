use gpui::{
    div, rgb, App, Bounds, Context, FocusHandle, Focusable, KeyDownEvent, MouseButton, Render,
    Window, actions, prelude::*, px, size,
};

use crate::storage::Storage;
use crate::todo::Todo;

actions!(todo, [AddTodo, Backspace, ClearInput]);

// Re-export actions so main can bind them
pub use self::{AddTodo, Backspace, ClearInput};

pub struct TodoApp {
    pub todos: Vec<Todo>,
    pub input_text: String,
    pub focus_handle: FocusHandle,
    pub input_focused: bool,
    pub caret_visible: bool,
    pub storage: Storage,
}

impl TodoApp {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let storage = Storage::new("todos.db");
        let mut todos = storage.fetch_todos();
        todos.sort_by_key(|t| (t.done, t.id));
        Self {
            todos,
            input_text: String::new(),
            focus_handle: cx.focus_handle(),
            input_focused: false,
            caret_visible: false,
            storage,
        }
    }

    fn sort_todos(&mut self) {
        self.todos.sort_by_key(|t| (t.done, t.id));
    }

    pub fn add_todo(&mut self, _: &AddTodo, _: &mut Window, cx: &mut Context<Self>) {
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

    pub fn backspace(&mut self, _: &Backspace, _: &mut Window, cx: &mut Context<Self>) {
        if !self.input_text.is_empty() {
            self.input_text.pop();
            cx.notify();
        }
    }

    pub fn clear_input(&mut self, _: &ClearInput, _: &mut Window, cx: &mut Context<Self>) {
        self.input_text.clear();
        cx.notify();
    }

    pub fn on_add_click(&mut self, _: &gpui::MouseUpEvent, _: &mut Window, cx: &mut Context<Self>) {
        if !self.input_text.trim().is_empty() {
            let text = self.input_text.trim().to_string();
            let inserted_id = self.storage.insert_todo(&text);
            let todo = Todo::new(inserted_id, text);
            self.todos.push(todo);
            self.input_text.clear();
            self.finalize_action(cx);
        }
    }

    pub fn toggle_done(&mut self, todo_id: usize, cx: &mut Context<Self>) {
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

    pub fn delete_todo(&mut self, todo_id: usize, cx: &mut Context<Self>) {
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
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, _, cx| {
                if let Some(key_char) = &event.keystroke.key_char {
                    if key_char.len() == 1 && !event.keystroke.modifiers.control {
                        this.input_text.push_str(key_char);
                        cx.notify();
                    }
                }
            }))
            .child(div().text_3xl().text_color(rgb(0xe0e0e0)).mb_4().child("📝 Simple Todo App"))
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
                            .on_mouse_up(MouseButton::Left, cx.listener(|this, _e, _w, cx| {
                                this.input_focused = true;
                                cx.notify();
                            }))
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
                                div().flex_1().text_color(rgb(0xaaaaaa)).child(format!("{}", todo.text))
                            } else {
                                div().flex_1().text_color(rgb(0xe0e0e0)).child(todo.text.clone())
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
                                    .on_mouse_up(MouseButton::Left, cx.listener(move |this, _e, _w, cx| {
                                        this.toggle_done(todo_id, cx);
                                    }))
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
                                    .on_mouse_up(MouseButton::Left, cx.listener(move |this, _e, _w, cx| {
                                        this.toggle_done(todo_id, cx);
                                    }))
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
                                    .on_mouse_up(MouseButton::Left, cx.listener(move |this, _e, _w, cx| {
                                        this.delete_todo(todo_id, cx);
                                    })),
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



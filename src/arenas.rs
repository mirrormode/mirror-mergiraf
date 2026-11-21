use std::cell::RefCell;

use rustc_hash::FxHashSet;
use typed_arena::Arena;

use crate::ast::AstNode;

#[derive(Default)]
pub struct Arenas<'a> {
    pub(crate) ast_nodes: Arena<AstNode<'a>>,
    pub(crate) ast_node_refs: Arena<&'a AstNode<'a>>,
    pub(crate) string_arena: Arena<String>,
    pub(crate) string_set: RefCell<FxHashSet<&'a str>>,
}

impl<'a> Arenas<'a> {
    pub fn new() -> Self {
        Default::default()
    }

    /// Store a string to extend its lifetime to that of the Arenas
    pub fn store_string(&'a self, string: &str) -> &'a str {
        let mut set = self.string_set.borrow_mut();
        if let Some(existing_string) = set.get(string) {
            existing_string
        } else {
            let copy = self.string_arena.alloc(string.to_string());
            set.insert(copy);
            set.get(string)
                .expect("The set must contain the value just inserted in it")
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::arenas::Arenas;

    #[test]
    fn store_string() {
        let arenas = Arenas::new();

        // storing the same string twice only allocates memory for one copy of the string
        let first_string = arenas.store_string("foo");
        assert_eq!(first_string, "foo");
        let second_string = arenas.store_string("foo");
        assert_eq!(second_string, "foo");
        assert_eq!(arenas.string_arena.len(), 1);
    }
}

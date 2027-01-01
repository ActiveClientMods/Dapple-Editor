//! Brings places back to how they are in the original, with the memory of where they came from.

use crate::node::Node;
use crate::path::Step;
use crate::tree::{NoSuchPlace, Tree, TreeKind};

impl Tree {
    /// Makes a place as it is in the original. Positions in lists count as in the original.
    ///
    /// A value around it that has all its original values again is restored as a whole. Otherwise
    /// the comments of another element would stay in it.
    pub fn restore(&mut self, steps: &[Step], root: &Node) -> Result<(), NoSuchPlace> {
        if root.find(steps).is_some() {
            self.put_back(steps, root)?;
        } else {
            self.remove_beside(steps, Some(root), &|_, node, step| {
                node.child(step).map(|(_, child)| child)
            })?;
        }
        let complete = (0..steps.len())
            .map(|length| &steps[..length])
            .find(|around| self.is_as_in(around, root));
        complete.map_or(Ok(()), |around| self.put_back(around, root))
    }

    /// Whether a place has the same values as in the original.
    fn is_as_in(&self, steps: &[Step], root: &Node) -> bool {
        let here = steps.iter().try_fold(self, |tree, step| tree.child(step));
        here.zip(root.find(steps))
            .is_some_and(|(tree, node)| tree.to_value() == node.to_value())
    }

    /// Takes a place from the original, which has to have it.
    fn put_back(&mut self, steps: &[Step], root: &Node) -> Result<(), NoSuchPlace> {
        let node = root.find(steps).ok_or(NoSuchPlace)?;
        if let Some((Step::Index(index), list)) = steps.split_last() {
            // Only in its own list does a position say where the element came from
            let is_own_list = self.is_own_place(list, root);
            let list = list
                .iter()
                .try_fold(&mut *self, |tree, step| tree.child_mut(step))?;
            let element = list.element_mut(*index)?;
            if is_own_list {
                element.origin = Some(*index);
            }
            element.value = Self::from_node(node);
            element.value.restored_from = (!is_own_list).then(|| steps.to_vec());
            return Ok(());
        }
        let is_own = self.is_own_place(steps, root);
        self.replace(steps, |_| Self {
            restored_from: (!is_own).then(|| steps.to_vec()),
            ..Self::from_node(node)
        })
    }

    /// Whether the original value that belongs to a place is the one at the same position.
    fn is_own_place(&self, steps: &[Step], root: &Node) -> bool {
        let mut tree = Some(self);
        let mut own = Some(root);
        for step in steps {
            own = own.and_then(|node| match tree {
                Some(tree) => tree.original_child(node, step, root),
                None => node.child(step).map(|(_, child)| child),
            });
            tree = tree.and_then(|tree| tree.child(step));
        }
        own.zip(root.find(steps))
            .is_some_and(|(own, node)| std::ptr::eq(own, node))
    }

    /// Remembers where values were that are as in the original again.
    ///
    /// They are shown with their original text. Without the memory of it, the next change next to
    /// them would take away that text and its comments.
    ///
    /// `original` is what belongs to the value, if the original has it.
    pub fn recall(&mut self, original: Option<&Node>, root: &Node) {
        let original = self.source(root).or(original);
        if let Some(node) = original
            && node.to_value() == self.to_value()
        {
            self.kind = Self::from_node(node).kind;
            return;
        }
        match &mut self.kind {
            TreeKind::Scalar(_) => {}
            TreeKind::Array(elements) => {
                for element in elements {
                    let origin = original.zip(element.origin);
                    let origin = origin.and_then(|(list, origin)| list.element(origin));
                    element.value.recall(origin, root);
                }
            }
            TreeKind::Object(properties) => {
                for (name, value) in properties {
                    value.recall(original.and_then(|node| node.property(name)), root);
                }
            }
        }
    }
}

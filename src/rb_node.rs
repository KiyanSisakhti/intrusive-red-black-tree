use crate::color::Color;

/// Abstraction trait for intrusive Red-Black Tree nodes.
///
/// Implement this trait on custom node structures.
pub trait RBNode {
    /// The concrete node type managed by the tree (typically `Self`).
    type NodePtr: Copy + PartialOrd + PartialEq;

    /// The key type used for ordering nodes within the tree.
    type Key: Ord + ?Sized;

    /// Returns a dangling or sentinel pointer representing "null" or empty.
    fn dangling() -> Self::NodePtr;

    /// Returns the parent node pointer of the target node.
    fn get_parent(node_ptr: Self::NodePtr) -> Self::NodePtr;

    /// Returns the current [`Color`] (Red or Black) of the target node.
    fn get_color(node_ptr: Self::NodePtr) -> Color;

    /// Returns the child node pointer in the specified direction.
    ///
    /// # Direction Mapping
    /// * `0`: Left child
    /// * `1`: Right child
    fn get_child(node_ptr: Self::NodePtr, dir: usize) -> Self::NodePtr;

    /// Sets the child node pointer in the specified direction.
    ///
    /// # Direction Mapping
    /// * `0`: Left child
    /// * `1`: Right child
    fn set_child(node_ptr: Self::NodePtr, dir: usize, child: Self::NodePtr);

    /// Updates the parent pointer of the target node.
    fn set_parent(node_ptr: Self::NodePtr, parent: Self::NodePtr);

    /// Updates the [`Color`] of the target node.
    fn set_color(node_ptr: Self::NodePtr, color: Color);

    /// Borrow a reference to the node's search/ordering key.
    fn get_key<'a>(node_ptr: Self::NodePtr) -> &'a Self::Key;
}

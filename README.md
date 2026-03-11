# Rust Example
Sample Example for the following topics:
- structs
- crates
- Ownership
- Borrowing
- Lifetimes

## Struct
- In Rust, a `struct` (structure) is a **custom data type** that lets you group related data together.
- Think of it like creating your **own type composed of multiple fields**.
- It;s one of the **core building blocks of modeling data** in Rust.

## Crate
- A **crate** is the **Fundamental unit of compilation, packaging, and distribution**.
- Think of a crate as a **Rust project or library that the compiler builds as a single unit**.

## Ownership
- Every value is **owned** by a single variable, struct, vector etc. at a time.
- Reassigning the value to another variable, passing it to a function, putting it into a vector etc., **moves** the value. The old variable cant be used anymore.

## Borrowing
- You can create many read-only references to a value that exist at the same time.
- You can't move a value while a ref to the value exists.
- You can make a mutable reference to a value *only if* there are no read-only references currently in use. One mutable ref to a value can exist at a time.
- You can't mutate a value through the owner when any ref (mutable or immutable) to the value exists.
- Some types of values are copied instead of moved (numbers, bools, chars, array, tuples with copyable elements)

## Lifetimes
- When a variable goes out of scope, the value owned by it is dropped (cleaned up in memory).
- Values can't be dropped if there are still active references to it.
- References to a value can't outlive the value they refer to.

The goal of ownership is to limit the ways you can reference and change data. This limitation will reduce the number of bugs + make your code easier to understand.



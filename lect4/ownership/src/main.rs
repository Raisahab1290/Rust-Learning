// ==============================
// How data is stored in stack and heap
// and how memory gets cleaned
// ==============================

/*

In general:

If the size of a value is known at compile time and is fixed,
it can be stored directly on the stack.

The stack:

- Works on LIFO (Last In, First Out) principle.
- Each function call creates a stack frame.
- Local variables are stored inside that stack frame.
- When the function returns (goes out of scope),
  its stack frame is popped automatically.

Important:
Stack popping only removes the stack data.
It does NOT automatically free heap memory by itself.


---------------------------------------
Heap Allocation
---------------------------------------

If the size of data is not known at compile time
or can change dynamically (like String, Vec, etc.),
then the actual data is stored on the heap.

Heap allocation process:

1. The program requests memory from the allocator.
2. The allocator finds a suitable free block.
3. It marks that memory as occupied (bookkeeping).
4. It returns a pointer (memory address).

That pointer is stored in a stack variable.

So in dynamic allocation:

Stack:
- Stores pointer + metadata (like length, capacity).

Heap:
- Stores the actual data.


---------------------------------------
Function Execution and Cleanup
---------------------------------------

When a function executes:

- A stack frame is created.
- Local variables are stored in that frame.
- If a variable owns heap memory,
  the stack stores the pointer to that heap memory.

When the function goes out of scope:

1. Rust automatically calls `drop()` for each variable
   in reverse order of creation (LIFO).
2. If the variable owns heap memory,
   its Drop implementation frees that heap memory.
3. After all variables are dropped,
   the stack frame is popped.

Important Correction:
Heap memory is NOT cleared automatically just because
the stack is popped.

Instead:
Rust first runs destructors (drop),
which free heap memory,
and only then removes the stack frame.

This prevents memory leaks and double frees.


---------------------------------------
-------- In RUST ---------
---------------------------------------

Rust does NOT use a garbage collector.

Instead, it uses:

RAII (Resource Acquisition Is Initialization)
+ Ownership model
+ Drop trait

By default, Rust automatically calls `drop()`
when a variable goes out of scope.

If the variable owns heap memory,
its Drop implementation frees that memory.

This cleanup is:

- Deterministic
- Happens at compile-time verified points
- Has zero runtime garbage collection cost


---------------------------------------
-------- Ownership Model ---------
---------------------------------------

Ownership is Rust’s system for managing memory safely
without a garbage collector.

The core rules of ownership are:

1. Each value in Rust has exactly one owner.
2. When the owner goes out of scope,
   the value is dropped.
3. Ownership can be transferred (moved).
4. You can borrow a value using references,
   but borrowing does not transfer ownership.

Why this exists:

Heap memory is anonymous.
Without rules, multiple variables could try to free
the same memory (double free),
or memory might never be freed (memory leak).

Rust prevents this at compile time by:

- Tracking which variable owns which data.
- Preventing use of moved values.
- Enforcing borrowing rules.
- Ensuring only one mutable reference exists at a time.
- Ensuring references never outlive the data they point to.

Move semantics:

When ownership is transferred:

    let s1 = String::from("hello");
    let s2 = s1;

The pointer is copied,
but s1 becomes invalid.
Only s2 remains the owner.

So only s2 will call drop().

This guarantees:

- No double free
- No use-after-free
- No dangling pointers
- No data races (with borrowing rules)

Ownership mainly exists to safely manage heap memory,
but it also governs general resource management
(files, sockets, mutexes, etc.).

*/

fn main() {
    //------OWNERSHIP RULES------
    // 1. Each value in rust has its variable that called its owner
    // 2. There can only be one owner at a time.
    // 3. when the owner goes out of scope, the value will dropped

    { // s is not valiud here, its not yet declared
        let _s = String::from("hello"); // s is valid from this point forward
        // do stuff with s 
    } // this scope is now over, and s is no longer valid
    
    // how variable and data interact

    let x = 5;
    let _y = x; //copied

    println!("{}", x);

    let s1 = String::from("hello");
    //let s2 = s1; //Move , (not shallow copy)
    let _s2 = s1.clone();

    println!("{},world!",s1);

    let a = String::from("nikhil");
    //takes_ownership(a); //Move , (not shallow copy)
    println!("{}",a); //as some_str goes out of scope , (used after move) that is why giving compile error

    let f = 9;
    makes_copy(f); //copy , not moved 
    println!("inside main function : {}",f); //as inetger got copied , we can use f here 

    let a1 = gives_ownership();
    let a2 = String::from("Bhatia");
    let a3 = takes_and_gives_back_ownership(a2);
    println!("a1 = {} a3 = {}",a1,a3);


    let mut s = String::from ("Hello world");
    let hello = &s[..5];
    let world = &s[6..];
    let string = &s[..];

    println!("{}",s);
    println!("{}",string);
    println!("{}",hello);
    println!("{}",world);

    let word = first_word(&s);
    println!("{}",word);
    s.clear();
    //println!("{}",word);  if we have an immutable reference to something, we cannot also take a mutable reference.

    //----string literals----
    let owned = String::from("Alice");   // a String  ✅ works
    let literal = "Bob";                 // a &str     ❌ ERROR!

    greet(&owned);     // fine
    //greet(literal);    // error

    greet1(&owned);     // fine
    greet1(literal);    // fine
}

fn _takes_ownership(some_str: String) {
    println!("{}",some_str);
} //this scope is now over, and some_str is no longer valid - which means 'a' is not valid 

fn makes_copy(some_int: i32) {
    println!("inside makes_copy function : {}",some_int);
}

fn gives_ownership() -> String {
    let some_string = String::from("Nikhil");
    some_string
}

fn takes_and_gives_back_ownership(a_string: String) -> String {
    a_string
}

fn first_word(s: &String) -> &str {
    let bytes = s.as_bytes();

    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return &s[0..i]
        }
    }

    &s[..]
}

fn greet(name: &String) {
    println!("Hello, {}!", name);
}
fn greet1(name: &str) {
    println!("Hello, {}!", name);
}
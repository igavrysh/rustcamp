Chapter 0: Building Up a Vocabulary
========================================

__Estimated time__: 4 days

> ❗️ To meet the first deadline, please open a Pull Request by Sunday of  the first week and include answers to at least one question in it.

Read through [Rust Book], and become familiar with basic [Rust] concepts, syntax, memory model, type and module systems.

Polish your familiarity by completing [Rust By Example] and [rustlings].

Read through [Cargo Book] and become familiar with [Cargo] and its workspaces.

The table below maps Rust concepts to their closest analogue elsewhere, so you can anchor new ideas to what you already know. Treat these as starting points, not equivalences - the "closest analogue" column is often where the differences matter most.

| Rust concept                    | C / C++                                                | Java / C# / Go (GC'd)                                     | Python / JS / Ruby (dynamic)                    |
| ------------------------------- | ------------------------------------------------------ | --------------------------------------------------------- | ----------------------------------------------- |
| Ownership & move semantics      | manual `new`/`delete`, `std::move`                     | no equivalent - GC owns everything                        | no equivalent - GC/refcounting owns everything  |
| Borrowing (`&`, `&mut`)         | raw pointers/references, no compile-time checks        | references (always shared, no exclusivity rule)           | references (always shared, no exclusivity rule) |
| RAII / `Drop`                   | destructors, RAII (C++)                                | `try`-with-resources (Java), `using` (C#), `defer` (Go)   | context managers (`with`, Python), `finally`    |
| Lifetimes                       | nothing enforced - dangling pointers are UB            | GC makes this moot                                        | GC makes this moot                              |
| Traits                          | abstract base classes, concepts (C++20)                | interfaces                                                | duck typing, protocols (Python), mixins         |
| `enum` (sum types / ADTs)       | tagged unions (manual), `std::variant`                 | sealed classes (Java/Kotlin-ish), no true ADT in C#/Go    | no true equivalent - usually classes or dicts   |
| `Option<T>` / `Result<T, E>`    | `nullptr`/error codes, `std::optional`/`std::expected` | `null` + exceptions, `Optional<T>` (Java)                 | `None` + exceptions                             |
| Static vs dynamic dispatch      | virtual functions (dynamic), templates (static)        | interfaces are dynamic dispatch by default                | always dynamic dispatch                         |
| Macros (declarative/procedural) | preprocessor macros, templates                         | annotations/reflection (no real macros)                   | decorators, metaclasses                         |
| Crate / module / package        | translation unit / namespace / library                 | package/namespace + build artifact                        | module/package + package manager entry          |
| Generics & monomorphization     | templates (compile-time, similar)                      | generics via type erasure (Java) or reified (C#/Go 1.18+) | not applicable - dynamic typing                 |

After completing these steps, you should be able to answer (and understand why) the following questions:

-----------------------------------------------
- What [memory model][31] [Rust] has? Is [Rust] single-threaded or multi-threaded? Is it synchronous or asynchronous? What are the memory layouts of `Box` and `Vector`? What are a heap and a stack? Where, but on heap and stack data could live in RAM?

> What [memory model][31] [Rust] has?

[Rust] memory model is not complete [ref](https://doc.rust-lang.org/reference/memory-model.html). There are a few pricniples:
* ownership - every value in Rust has ownership
* dropping - when the owner goes out of scope, its value is dropped and memory is freed
* single ownership - value can only have single owner at any moment

> Is [Rust] single-threaded or multi-threaded?

When "Hello world" program is launched its single threaded. [Rust] have support for threading in standard library + Send and Sync traits support. Also there is a channels support, locks(rwlocks), mutexes, atomics and other sync primitives etc.

> Is it synchronous or asynchronous?

Rust out of the box is synchronous. There are `async` `await` language keywords + `Future` are present but there is no async runtime baked into the language. In order to use those featurs, multiple async runtime frameworks exist:
* just don't use it - write sync code, std - for simple programs
* **tokio**, async-std - for io heavy tasks
* **smol**, **bare-metal** - for embeded/constrainted programming

> What are the memory layouts of `Box` and `Vector`?

* `Vec<T>` is a fat pointer. On a stack `Vector` stores:
  * `buff: RawVec`, fat pointer to the heap with data
    * `ptr: Unique<T>` - pointer, transitively also stored on stack
    * `cap: usize` - vec capacity, stored on a stack as part of `buff` -> as a part of `Vec<T>` itself
    * `alloc: A` - value of heap allocator, can be custom defined, 0-size struct that implements allocation of heap (calling system functions using ABI Application Bindary Interface) - 0 size
  * `len`, length of the vector
    [ref](https://doc.rust-lang.org/std/vec/struct.Vec.html):
    ```
                ptr      len  capacity
          +--------+--------+--------+
          | 0x0123 |      2 |      4 |
          +--------+--------+--------+
                |
                v
    Heap   +--------+--------+--------+--------+
          |    'a' |    'b' | uninit | uninit |
          +--------+--------+--------+--------+
    ```
      * TODO: `Vec<_>::into_boxed_slice()` - convert from Vec to Boxed slice - check how it works

* `Box<T>` can be thin or fat pointer. Main diff b/w `Vec` and `Box` is that `Box` is not growable, while `Vec` is growable. Examples:
  * `Box<i32>` e.g. `let t = Box::new(42);` - 1 word pointer, will allocate heap memory for i32, will put compile time constant into heap, and will put t - thin pointer to a stack
  * `Box<[T]>` - fat pointer to slice (heap pointer, len) - 2 words stored with a pointer. Its some black magic done by complier and not visible thru `Box` source. Something like when `Box<[T]>` / `Box<str>` / `Box<dyn Trait>` is initialized, compiler decides that it should be
  * `Box<dyn Trait>` fat pointer to object of `Trait` on the heap, ptr to heap and vtable
  * how `Box` can be sometimes thin Box<i32>, Box<[T, len]> and sometime fat pointer (`Box<T>`, `Box<dyn T>`) - inside the box there is only `Unique` pointer to heap + allocator.

Few examples:
* `Box<i32>` - i32 is sized, `Box<i32>` is a thin pointer cos we know the size of i32 at compile time
* `Box<[T]>` - [T] - Unsized cos its size is stored with fat pointer, so in heap `[T]` is just a stream of bytes (blob), and we don't know where it ends e.g. `Box<[T]`> or `&[T]` will save len next to heap pointer and we call it a fat pointer
* `&Vec<i32>` - thin pointer, sized cos Vec in this case is stored on stack and have 3 words: len + cap + ptr, e.g. but not always:
```
let heap_vec: Box<Vec<i32>> = Box::new(vec![1, 2, 3]);              // vec struct is stored in heap as Box putes wrapped value on heap
let r: &Vec<i32> = &*heap_vec; // reference to Vec stored on heap   // trick here, Vec<i32> struct: ptr+len+cap is stored on heap now
```

>  What are a heap and a stack?

Two types of memory that can be used to allocate objects/variables:
* Stack is used for data structures (parts of data structs) size of which is known before running program. Stack is the fastest as it does not need memory freeing as with heap. I assume its cos when the variable is dropped out of stack, the pointer is just bumped up which is standard cpu-register cycle. On the other side, heap memory freeing is quite heavy op, and depends on os mechanisms, there is no guarantee of how fast memory is going to be allocated or deallocated
* Heap is used for dynamically-sized data types. When the variable/object is stored on stack, its deallocated after exiting the scope. Heap memory can survive exiting the scope as long as pointer survives

> Where, but on heap and stack data could live in RAM?

```
[ stack ]
 ↓ ... ↑
[ heap  ]
[ bss   ]
[ data  ]
[ text  ]
```
* BSS segment (Blocked Stored by Symbol), for `static mut` and unitialized global static constants that default to 0. Env variables, program args and their count

* Data segment stores statically allocated data, that is initialized. Local static variables

    There is some advanced code when vector (fat pointer) also can be stored in static (data of this vector still going to be stored on head)
    ```rust
    static Lazy<Vec<i32>>
    ```
    in this case, fat pointer - e.g. `pointer` to heap for actual data, `length` and `capacity` is stored in data segment

* Text segment - that stores compiled commands of program being executed (os loads program into this memory zone before execution) + string literals are stored here (supposedly)

    Also I assume that all literals, string or number literals
    e.g. in rust:
      ```rust
      static MY_STATIC_VARIABLE: &str = "HELLO WORLD"
      ```
    or like
      ```rust
      fn bar<'a>(x: &'a i32, y: &'a i32) -> &'a i32 {
          if *x < 10 {
              return y
          }
          x
      }
      fn foo(x: &i32) -> &i32 {
          let y = &42;
          bar(x, y)
      }
      fn main() {
          let x = 1;
          println!("{}", foo(&x));
      }
      ```
    Literal 42 in function `foo` is stored in text segment (as a part of assembly instructions to cpu)

    Actual values, e.g.number literals are stored and read directly from program memory (text segment, compiled assembly instructions)
      ```
      fn main() {
          // are 1 & 2 & 42 are stored text segment, before being added to vector, and stored eventually on heap
          // as data part of fat pointer
          lect v = vect![1,2,42];
      }
      ```

* Thread local storage (e.g. variables wrapped `thread_local!` - learning in progress...)

* Memory mapped/Os managed regions - file i/o - i assume that disk flushes are dont from this memory cache. Also this one type is used for sharing data b/w processes. Also I read somewhere that GPU bufferes can be allocated here

-----------------------------------------------
- What runtime [Rust] has? Does it use a GC (garbage collector)?

Runtime is something exist to run program but was not directly written by lang user. Its a code around your program, or you might also call it environment.

Typical components:
* GC - absent in Rust, Rust uses ownership, borrowing, and lifetimes instead for memory management. Though GC was included and later excluded from early Rust versions...
* Interpreter - absent in Rust as its a compiled lang, good example of langs with interpretors: Python in standard usage has interpreter
* JIT Compiler - absent in Rust, Rust programs are binaries compiled for specific cpu arch. Langs like Java, C# have JIT. Also Python has PyPy, etc - JIT compilers used to run Python in more optimal way
* How values are represented in memory - lang specific

-----------------------------------------------
- What is special about slice? What is the layout of Rust standard data types? Difference between fat and thin pointers?

> What is special about slice?

Slice is a fat pointer. Slice is not owning any data. Slice consists of 1) the data pointer and 2) length variable, stored as a fat pointer.
Some interesting example when fat pointer can reference data on stack. There are also examples when fat pointer can reference static memory and of course heap memory
```
fn main() {
    let arr = [1, 2, 3];              // `arr` is on the stack
    let slice: &[i32] = &arr[0..2];   // `slice` is a fat pointer to stack memory
    println!("{:?}", slice);
}
```

> What is the layout of [Rust] standard data types

* Primitive types:
  * `u8`, `i8`(1 byte)
  * `u16`, `i16`(2 bytes)
  * `u32`, `i32`, `f32`(4 bytes)
  * `u64`, `i64`, `f64`(8 bytes)
  * `usize`, `isize`(8 bytes for 64bit arch, platform dependant)
  * `bool`(1 byte)
  * `char`(4 bytes-unicode scalar)
* Pointer types:
  * `*const T`, `*mut T`, `&T`, `&mut T`(8 bytes, platform dependent, thin pointers)
  * `&[T]`, `&str`(16 bytes,fat pointers, `ptr`+`len`=8+8)
  * `&dyn Trait`(16 bytes,`ptr`+`vtable ptr`)
* Collections:
  * `Vec<T>`(24 bytes, `ptr`+`len`+`cap`=8+8+8 bytes)
  * `Box<T>`(8 bytes, thin pointer to heap)
  * `Box<[T]>`(16 bytes, fat pointer to heap)
  * `String`(24 bytes struct with, `ptr`+`len`+`cap`)
  * `Option<Box<T>>`(8 bytes, thin pointer-some advanced optimization for storing `None`: all zeros => None enum option type)
  * `Option<&T>`(8 bytes, none is null pointer)
* `HashMap<K,V>`(advanced memory layout), `HashSet<T>`(`=HashMap<T,()>`), `Option<T>`(like T, due to some tricks in optimizations)

> Difference between fat and thin pointers?

* Thin pointer - 8 bytes, just points into different memory types: stack, heap, data segment(static). Ex: `*const T`, `*mut T`, `&T`, `&mut T`, `Box<T>`, `Arc<T>`
* Fat pointer - 16 bytes (`&[T]`, `&str`, `&dyn Trait` only as of now) - has extra metadata - `len` stored along with pointers. Memory segment it points to have no idea how long is the blob - hence term `Unsized` type which is applied to memory space to fat pointer points to (e.g. `str` in `&str` or `[T]` in `&[T]`)
  * As of now multi trait fat pointers `dyn Trait1 + Trait2`  can take more than 16 bytes, but they are under experimental version + the same for custom dynamically sized types, with custom metadata)

-----------------------------------------------
- Why does [Rust] have `&str` and `String` types? How do they differ? When should you use them? Why str slice coexists with slice? What is the difference between `String` and `Vec`?

> Why does [Rust] have `&str` and `String` types? How do they differ?  When should you use them?

There is no clear winner: tradeoff b/w speed and functinality (copy fat pointer vs heap allocation, mutability+ownership vs lighweightness+performance). I ve head cases when Strings were replaced with &str and it was significant boost in performance for 3-4y product rewrite, but genrally don't have intuition now on what's better, use whatever satisfies requirements and generates less code. No code...no problem...🍸)

* `&str`:
  * lightweight
  * borrowed
  * fat pointer (`len`+`ptr`)
  * not mutable
  * usually used as `fn` parameter, read-only, not owning data
  * have to carry around lifetime e.g. `'a` or use `'static`
* `String`:
  * alloc-dealloc heavy
  * owned data structure
  * struct with `ptr` to heap allocated data
  * mutable, owning usually used for owning data inside `struct`
  * easy to deal with lifetimes, `cap`, `len` inherited from Vec under the hood

Why I should give priority to `&str` over `String` in function args? Is it cos of `String` can be derefed to `&str` in due to deref coercion, while `&str` -> `String` cannot be converted that fast.
* `&String` -> `&str`: [ref1](https://github.com/rust-lang/rust/blob/da80ed0708a09dc096c184345d6eb42cbcd50a1e/library/alloc/src/string.rs#L2842), [ref2](https://github.com/rust-lang/rust/blob/da80ed0708a09dc096c184345d6eb42cbcd50a1e/library/alloc/src/string.rs#L1055-L1059)
* Vec<u8> -> &[]: [ref3](https://github.com/rust-lang/rust/blob/da80ed0708a09dc096c184345d6eb42cbcd50a1e/library/alloc/src/vec/mod.rs#L3852-L3859)


> Why str slice coexists with slice?

`&str` vs `&[T]`, both are fat pointers and point to bytes somewhere in memory

`&str` = `&[u8]`
  `+` UTF8 checks
  `+` custom string-domain related api like (`contains()`, `split(...)`, `to_uppercase()`, etc.)

> What is the difference between `String` and `Vec`?

`String` is `pub struct String { vec: Vec<u8> }` + custom api related to strings + utf8 validations (e.g. `String` maintains utf8 validity invariant)

-----------------------------------------------
- What static typing means? What are the benefits of using it? Weak vs strong typing? Implicit vs explicit typing?

> What static typing means? What are the benefits of using it?

Static typing means that types are identified and known during compile time ([Rust],C,Java). Vs dynamic typing(JS,Ruby,Python) where types are identified during runtime

Static typing benefits: faster program execution, less errors that go to prod unnoticied, errors are more likely identified before/during compilation, code(types) self identification

> Weak vs strong typing?

* Strong typing([Rust],Java,Python) means that complier strongly enforces type rules, fails to compile in case of "standard" rule breaks. Implicit conversions are not allowed/rare
* Weak typing compiler(C) / interpreter(JS) has relaxed rules as for type mismatches. Combining different types can generate unexpected result, depending on order of operations and typing on left-handside and right-handside. There are rules about implicity type conversions accessible after compiler/interpreter deep dive - a large space for erros and poor code documentation - but flexible and technology that suits web well

> Implicit vs explicit typing?

* Implicit typing - compiler can derive the type based on literals, general rules & source types used in expressions
* Explicit typing - developer has to specify type of var/fn(closure) in code (int, float, Integer in old Java)

-----------------------------------------------
- What are generics and parametric polymorphism? Which problems do they solve?

Generics and parametric polymorphism are the same. Its when `fn` or `struct` can have a wildcard - abstraction + optional trait filtering so that the same logic and   code can be re-used to autogenerate multiple verions of `fn` or `struct`.

The main benefit - type safety is maintained with low effort: both coder and runtime([Rust]'s cherry on tops). In [Rust] there is no performance overhead of using specific version of generic `fn` when compared to the same non-generic functions

But again, fatter binary -> no free lunch: `rustc` will duplicate `fn`s and `struct`s for every specific mapping (e.g. `T=i8`, `T=f32`) used in the code

-----------------------------------------------
- What are nominative typing and structural typing? What is the difference?

* Nominative typing: types that have same fields/apis but different names are treated as different types (Rust, C, Java, Swift)

* Structural typing: types that have same fields/apis but different names can be treated as same types (Smalltalk, ObjectiveC, TypeScript, Go). I like the term duck typing: if it flies like a duck, quacks like a duck, and poops like a duck - its a duck. This pattern is the core principle behind Smalltalk and canonical-legacy OOP)

-----------------------------------------------
- What are traits? How are they used? How do they compare to interfaces? What are auto trait and blanket impl? Uncovered type? What are marker traits?

> What are traits? How are they used? How do they compare to interfaces?

Traits are like interfaces/protocols in other languages (Java etc). Its a set of methods signatures+names that type should implement.

The main diff of [Rust] traits vs Java interface: as [Rust] have zero-cost abstructions principle, static dispatch is a way in rust to add trait (aka interface) adherence without runtime overhead (static dispatch e.g. `impl<T: Trait>`  vs dynamic dispatch e.g. `dyn Trait`  that adds overhead on methods/`fn`s calls)

Trait can be used to expand functionality of external/internal lib types. When the type is defined in external lib, but user wants to expand functionality of type, `impl NyTrait for LibDataType`. Limitation: either external trait or external type, but not both:
* Trait impl for local type (same module)	 - can access private fields of local type
* Trait impl for local type (different module) - no access to private fields, unless field is public or pub(crate)
* Trait impl for external type - no access to private fields (same in Java, but there is hacky way to do this thru reflection, language support in ObjC and Swift for Categories aka extensions)

> What are auto trait and blanket impl?

Auto trait - when compiler automatically implements trait based on type's content (data types). E.g. `Send`, `Sync`, `Unpin`, `UnwindSafe`, `RefUnwindSafe` engineer does not implement them, but compiler decides, based on type's contet

Blanket impl - when you implement trait and its applied to multiple other types due to generic parameter:
```
impl<T: Display> ToString for T {
    fn to_string(&self) -> String {
        format!("{}", self)
    }
}
```

another example `Into` -> `From`

> Uncovered type?

* uncovered type is when trait is implemented for type without being wrapped by another type: e.g. `impl<T> MyTrait for T` in this case `T` in uncovered
* covered type - generic type parameter if it is contined inside the container like `T` in `Vec<T>`

There are some implications about boundaries and logical checks - [Rust] orphans rules that enforces rules to avoid `impl` conflicts, some `crater` level checks etc
but its not accessible to me why & what now

> What are marker traits?

When you mark type with trait. This trait has 0 methods to implement. Used as an indicator `Send`, `Sync` - safe to move ownership, shared reference to a type that is marked with trati b/w threads. `Sized` - in many cases implemented by `rustc`, type that implements this trait have fixed layout and can be placed in stack, or be placed in struct. `Unpin` - type can be moved from stack and heap, variable reassignment (move b/w stacks)

`Copy` `Eq` (==, !=, <,) `PartialEq` (==, !=) - also market traits

-----------------------------------------------
- What are static and dynamic dispatches? Which should you use, and when? What is monomorphization?

> What are static and dynamic dispatches? Which should you use, and when?

Static dispatch - complier knows the generic parameter(s) values used in code and generates versions of functions (type-binded) that are used in code. As a result zero-cost runtime generics but application binary bloat.
Example:
```
fn print_value<T: Display>(val: T) {
    println!("{}", val);
}
```
Use generics without paying the runtime cost (linked to Vtable lookups in dynamic dispatch), but in static dispatch + generics

Dynamic dispatch - the actual method to be called is identified during runtime, with minimal but still non zero runtime cost.
* Fat pointer has 2 parts: pointers to metadata and vtable. Metatdata pointer is a pointer to struct(object) and there is no limitation for location of this pointer
* Method to call is identified based on vtable lookup. The function is stil generated for every type for which trait is implemented and used, still fat binary (as with static dispatch) but extra hop to vtable and/or to metadata/vtable pointer - disabling branch prediction and cpu caching features.

Example:
```rust
fn print_value(val: &dyn Display) {
    println!("{}", val);
}
```

dyn is used:
* heterogenious collection
* different loggers (example below)
* recursive structures
* writing dynamicly loaded lib

```rust
use log::{Log, Metadata, Record, Level, LevelFilter};
struct SlackLogger {
    webhook_url: String,
    min_level: LevelFilter,
}
impl Log for SlackLogger {
    fn enabled(&self, metadata: &Metadata) -> bool {
        metadata.level() <= self.min_level
    }
    fn log(&self, record: &Record) {
        if self.enabled(record.metadata()) {
            if record.level() == Level::Error {
                println!("[SLACK ALERT to {}] 🚨 {}: {}", self.webhook_url, record.level(), record.args());
            } else {
                println!("[LOCAL LOG] {}: {}", record.level(), record.args());
            }
        }
    }
    fn flush(&self) {}
}
fn create_logger(url: &str, level: LevelFilter) -> Box<dyn Log + Send + Sync> {
    Box::new(SlackLogger {
        webhook_url: url.to_string(),
        min_level: level,
    })
}
```

> What is monomorphization?

Its the process [Rust] uses to identify all combinations of generic parameters used in code and function/data type variants generation + variants inclusion into binary on complile time. This is done to facilitate Static dispatch in [Rust]

compiler can even inline the function

-----------------------------------------------
- What are a crate, a module, and a package in Rust? How do they differ? How are they used? What is a workspace?

* Crate is a minimal unit of complication in [Rust]. One crate <=> one `rustc` artifact. Binary crate, defined in `main.rs`, library crate is defined in `lib.rs`
  * `main.rs -> main-name` `main-name` is chosen for `rustc` run as parameter
  * `lib.rs -> lib_my_name.rlib` ...`lib_my_name` is chosen for `rustc` run as parameter

* Module is a way of structuring code in separate, coherent hierarchy. Equivalents in other languages: packages in Java or namespaces in C++
  * can be defined in code `mod a { mod b { ... } }` and/or in subfolders with `lib.rs` for accessibility, visibility definitions for fns,types,consts etc

* Package - Cargo term. `Cargo.toml` defines package. One package can contain one library crate & can contain multiple binary crates
  * `Cargo.toml` in root folder, maintained by `cargo` commands

* Workspace - Cargo term. Multiple `Cargo.toml` in subfolders and one root `Cargo.toml` to rule them all... where workspace is defined
  * `Cargo.toml` to manage workspace in root folder, maintained by `cargo` commands + subfolders play role as subsystems with their own and separate `Cargo.toml`s for package management

-----------------------------------------------
- What is cloning? What is copying? How do they compare? What is trait Drop for? What is special about this trait?

* `Clone` is not a deep copy. Its 'deep enough' to give us an object of identical and independent ownership of what we started with, but no deeper" [ref](https://news.ycombinator.com/item?id=27267662#:~:text=%7C%20Hacker%20News.%20Hacker%20Newsnew%20%7C%20past,what%20you%20started%20with)%2C%20but%20no%20deeper%22.)


is a trait that "usually" stands for a deep copy mechanism in [Rust]. Identical object is created with sepate memory allocation. This is usually slow and expensive. Applited explicity, e.g.

```rust
let original = String::from("Hello, Rust!");
let duplicate = original.clone();
```

Exclusion for `"usually" deep copy` is `Arc::clone`:
```rust
let original_string = String::from("foobar");
let my_arc = Arc::new(original_string);
let another_arc = my_arc.clone();
```
In this case only referece counter Arc is pointing to (and stored on heap) gonna be incremented. And the same pointer to the heap is going to be returned. In this case that data structure on heap owns whats inside Arc. Its only dropped when referece counter inside is reduced to 0. Its reduced every time Arc pointers are dropped at the end of their lifetimes.

More interesting case is `let my_arc = Arc::new("foobar");`. In this case Arc allocates space on heap for 16 byte(pointer+length) slice = `&'static str` + reference counters. "foobar" is not copied to heap and stays read-only memory segement, loaded from executable file where "foobar" is baked in during compilation:
```
[Binary Read-Only Data]
+-------------------------+
| "foobar"                | <-------------------+
+-------------------------+                     |
                                                | (points to static text)
[Heap]                                          |
+--------------------------------------------+  |
| Arc Allocation                             |  |
|   Strong Count: 1                          |  |
|   Weak Count:   1                          |  |
|   Data:         [ptr: 0x1234, len: 6] -----+--+
+--------------------------------------------+
```


* `Copy` is a shallow copy of a value, bitwise, shallow and cheap. Implemented for simple types: `i32`, `bool`, `char`, `f64`, `[i8; 2]`, etc. Usually applied automatically on assignment. Goes hand in hand with `Clone`, so `=` and `.clone()` are the same.

* `Drop` is a trait to be implemented to add custom cleanup logic (write log logic, flush to disk, close file/socket, graceful shutdown, free external resources). Everytime variable goes out of scope, or ref count is dropped to zero, `drop()` method from `Drop` trait is called by compiler. You cannot call `drop()` manually in code.
  * `Drop` and `Copy` cannot be both implemented - `rustc` rule

`Copy` is a bitwise value duplication, both original and new value live in memory independently, complier does not track how many copies exist
`Drop` when the value goes out of scope, the `drop()` is autocalled by complier (`drop` instruction is auto-added into binary code), used to release resources: files handlers, sockets, memory. Complier must ensure that its called once - otherwise system fault going to happened double memory freeing, file handler double released

What if?...
e.g. in hypothetical situation Drop and Copy are both implemented for FileHandler:
```
#[derive(Copy, Clone)]
struct FileHandler;
impl Drop for FileHandler {
    fn drop(&mut self) {
        println!("Dropped!");
    }
}
fn main() {
    let fh_a = MyType;
    let fh_b = fh_a; // fh_b is a copy of fh_a, both refer to the same file

    // both fh_a and fh_b go out of scope, both call drop on the same file handler -> system error generated
}
```

Copy does not have Drop?

When drop is not called - forget - cycleced memory thru rc
Order of drop calls - reverse order to hierarchy, c

-----------------------------------------------
- What is immutability? What is the benefit of using it? What is the difference between immutability and const?

Immutability (`let x = 42;`) means forward declaration for a variable bounded to value, that this value won't be changed.

This simplifies code understanding and defines a clear contract without code deep dive, also protects from violating initial assumptions and designs.

Immutable var is any var by default in [Rust], unless specified otherwise (with `mut` keyword). The value should not be known at complie time, can be stored on stack, assigned from `fn` parameter, should be once set and newer mutated within a code block/scope. Immutable variable can be quickly converted to mutable with changes in code `let x = 42;` -> `let mut x = 42;`

Const `const X:i32 = 42;`, value must be known at complile time. Its stored in read-only memory (data segment), scope is static/global. The value is added to the binary as instruction. Const-s cannot be converted to mutable.

immutability is linked to concurrency - e.g. you don't need to sync memory b/w threads with immutability - e.g. you don't need to sync the state

-----------------------------------------------
- What are move semantics? What are borrowing rules? What is the benefit of using them?

> What are move semantics?

Ownership of value is transferred from one variable to another (reassignment, fn call and passed as parameter), and original variable cannot be used anymore when the value is moved. This rule is enforced by compiler.


> What are borrowing rules?

You are allowed to have either multiple unmutable borrows (e.g. `&T`s aka imutable reference) or only one mutable borrow (`&mut T` aka mutable reference ) at a time, otherwise the compiler gonna drop an error on compilation time.

> What is the benefit of using them?

This completely eliminates data races at compilation level. As result there won't be situation when read reference we are holding to points to modified by other reference value (that can be corrupted now), without realizing it. Compiler gonna callout for this case and fail compilation until exclusivity rule is granted (either many `&T`s or exactly one `&mut T` but not both)

-----------------------------------------------
- What is RAII? How is it implemented in [Rust]? What is the benefit of using it?

RAII stands for Resource Acquisition Is Initialization. Its design pattern that described automatic resource allocation and deallocation using resource lifetime, aka resource being created and dropped.

In [Rust] RAII is impelemented in [Rust] with:
* lifetimes
* `Drop` trait
* compiler check for single resource ownership (also +smart pointers)

Benefit: efficient memory management without gc, and with minimal overhead. This design is alternative to GC that mitigates GC pauses and latency spikes and pays a small overhead of having on-going resources allocation and deallocation as resources go thru their lifetime during application run.

-----------------------------------------------
- What are lifetimes? Which problems do they solve? Which benefits do they provide?

Lifetimes is a compile time feature of [Rust]. Lifetime allows to enforce complie time checks about validity of reference so that null pointer exception-like erros won't ever happen in runtime. All those kind of erros are caught on compile time, lifetimes play a crucial role in identifying if the pointer is still valid in given scope.  Problem that Lifetimes solve: with lifetimes references never point to a value / memory that has already been freed + benefit of using references safely without runtime checks - all runtime checkes are either resolved on complication phase or in `unsafe` code in guarded places :)
Benefits: no gc, mem safety, complie checks - no runtime overhead=zero cost abstrucation, safe concurrency, clear-well defined ownership model verified on compile stage

-----------------------------------------------
- What is an iterator? What is a collection? How do they differ? How are they used?

> What is an iterator?

Iterator - a trait that provides a mechanism to start, continue and finish checking continer (Collection, sequence of numbers, IO stream) items iteratively

Iterator is used to walk thru the Collection, but not always. Iterators can also:
1. Generate math sequences, infinite numbres etc `(0..)`
2. Iterator that yeilds the same number: `std::iter::Repeat`
3. Iterator that yeilds lines read from IO stream - e.g. file on disc, network socket (e.g. `std::io::BufRead::lines`). The data is read iteratively as `next` is called, instead of reading it all at once into some local array

Iterator is lazy in Rust. E.g. creating iterator or applying function/transform to it (`map`, `filter`) does nothing.

Calling consumer on interator only starts the work. Consumer (like `.collect()`, `.sum()`, `.count()` or `for`) internally calls `.next()` of iterator and iterator starts traversing container.

Good example:
```rust
let doubled_even_numbers = (1..10_000_000).filter(|x| x % 2 == 0).map(|x| x * 2); // triggers nothing - no cpu cycles are spent on iteration
let result: Vec<i32> = doubled_even_numbers.collect(); // work is done here
```

infinite nums with take n:
```rust
let infinite_numbers = 1..;
let squared_even_numbs = infinite_numbers.filter(|x| x % 2 == 0).map(|x| x * x);
let first_five: Vec<i32> = squared_even_numbs.take(5).collect();
```

infinite iterator:
```rust
let infinite_fives = std::iter::repeat(5);
```

> What is a collection?

* Collection - struct that stores and manages items
Widly known collections in Rust
1. Lists
Vec<T>
VecDeque<T>
LinkedList<T>
2. Maps+Sets
HashMap<K, V>
BTreeMap<K, V>
HashSet<T>
BTreeSet<T>
3. Heaps
BinaryHeap<T>

> How do they differ? How are they used?

Collection can be iterated using iterator. Collection is bounded - located in memory, iterator can be unbounded. Collection fills up the memory, stores data and have methods/api for user to work with it. Iterator is usually shallow, has minimal data and either has ephemeral state representation or references collection with shallow metadata.

-----------------------------------------------
- What are macros? Which problems do they solve? What is the difference between declarative and procedural macro?

Metaprogramming is done with macros in rust. Macros solve the problem of code-generation - written once, generates for every use pattern. Implementing traits with min code boilerplate.

Procedural macros can manipulate code - this can be done on token level - very granular approach - operate on abstruct syntax tree - compiler code internal representation, written as [Rust] functions

Declarative aka `macro_rules!` simple code generation without compiler internals use, repetetive code generation

-----------------------------------------------
- How code is tested in [Rust]? Where should you put tests and why?

Unit Tests are put in the same files as code. Easier to test and modify / implement, in the same module, inside `#[cfg(test)] mod tests { ... }` block. Private module specifics is accessible from the same module.

Integration tests are put in the `tests` folder at crate root. Only public API. Each `.rs` file has a separate binary.

`cargo test` is used for running tests

doc tests in comments

-----------------------------------------------
- Is [Rust] an OOP language? Is it possible to use SOLID/GRASP? Does it have inheritance? Is Rust a functional language? What variance rules does Rust have?

Rust combines many paradigms, functional and oop (still does not allow inheritence). Also [Rust] supports imperative and system programming.

> Is [Rust] an OOP language?

Yes
* Encapsulation [SUPPORTED], with `pub`, `mod`, `struct`
* Polymorphism [SUPPORTED], via traits + static & dynamic dispatch
* Abstraction [SUPPORTED], with generics, modules, trait bounds
* Inheritence [NOT SUPPORTED/PARTIALLY], only composition thru trait composition, no struct inheritance

thing we discussed - presence of `self` makes Rust object-oriented

>  Is it possible to use SOLID/GRASP?

Yes
* Single Responsiblity - functions / modules
* Open/Closed - traits and generics
* Liskov Substitution - with trait objects (`dyn Trait`)
    > "Objects of a superclass should be replaceable with objects of a subclass without altering the correctness of the program."
    > — Barbara Liskov
    - why not for RUST?
* Interface Segregation - atomic traits
* Dependency Inversion - dynamic dispatch, trait based injection

> Is Rust a functional language?

Yes
* functions are first class (`fn`, closures, `Fn` traits), closures with type inference
* higher order funcs (`map` etc)
* immutability by default
* pattern matching (`match`, `if let`)
* algebraic data types - similar to Standard-ML

>  What variance rules does Rust have?

* Covariance
safely shorten the lifetime of a value: `&'a T`  - for lifetimes its always save to pass `&'long T` into function that accepts `&'short T` if `'long` outlives `'short`

* Contravariance
a function that takes a shorter lifetime can be passed to a place that expects a longer one — hence, function argument types are contravariant. `fn(&'a T)` e.g. function inputs go "backward"

* Invariant
`&'a mut T` - prevents aliasing + mutation issues, e.g. any type that allows read or write data must be invariant - to prevent writing short lived data into long lived container


> Good example: if 'long outlives 'short, a &'long T is accepted anywhere a &'short T is wanted - a longer-lived shared reference is always safe to shorten. That's covariance. Now the one worth reasoning through: why does that exact substitution become unsafe for &mut T - say &mut Vec<&'short str>? Work through that single case and invariance stops being a > definition and becomes a rule that's protecting you. A couple of sentences on the &mut case is all I'm after.

if `&mut Vec<&'long str>` is allowed to be subyped by `&mut Vec<&'short str>`, I would be able to push shorter lived slice to longer lived collection and when short lived is deallocated, the owner `&mut Vec<&'long str>` would try to read it hoping its long lived insdie and fail cos its trying to read dangling pointer.

why its invariant:
* If Rust allowes to pass a `&mut Vec<&'long str>` where a `&mut Vec<&'short str>` is expected:
  1. function that accepts vec thinks that it can push values with `'short` lifetime string
  1. it pushes local short lived string
  1. outside the function, caller thinks it has `&mut Vec<&'long str>` while in reality `'short` lived object was pushed there - it can read the string pushed on 1. and figure out that is has been deallocated
* If Rust allows to pass `&mut Vect<&'short str>` to function that expects `&mut Vec<&'long str>`  - the function can read an existing element out of vector cos it expects it to live for `'long`. But in reality it lives for `'short` and as soon as it expires, that variable inside of function would point to deallocated memory.

variance table I found:

| Type                    | Over 'a   | Over T        | Over U    |
| ---                     | ---       | ---           | ---       |
| `&'a T`                 | Covariant | Covariant     | -         |
| `&'a mut T`             | Covariant | Invariant     | -         |
| `Box<T>`, `Vec<T>`      | -         | Covariant     | -         |
| `*const T`              | -         | Covariant     | -         |
| `*mut T`                | -         | Invariant     | -         |
| `Cell<T>`, `RefCell<T>` | -         | Invariant     | -         |
| `fn(T) -> U`            | -         | Contravariant | Covariant |

this one is very interesting example I ve generated with Gemini:
```rust
fn safe_swap<'a>(mut_long: &mut &'a str, mut_short: &mut &'a str) {
    // This is completely safe because both sides are guaranteed to live
    // at least as long as 'a
    std::mem::swap(mut_long, mut_short);
}

fn main() {
    // this works
    let mut long_lived = "I live forever";
    // !!!but this doesn't
    // let long_lived: &'static str = "I live forever";
    {
        let short_lived = String::from("temporary");

        // At this call site, static_string's reference type is implicitly
        // coerced from `&'static str` to `&'a str` to match short_lived.
        safe_swap(&mut long_lived, &mut short_lived.as_str());

        // Inside this block, static_string now points to "temporary".
        // This is safe because "temporary" is still alive here.
        println!("Inside block: {}", long_lived);
    }

    // The borrow checker will catch you here!
    // You cannot read `static_string` here because its lifetime was coerced
    // down to the inner block's scope, and that scope has ended.
    //println!("{}", static_string); // <- Un-commenting this will cause a compile error
}
```

inheritence - deref trait

-----------------------------------------------
After you are done, notify your lead in an appropriate PR (pull request), and they will examine what you have learned.

_Additional_ articles, which may help to understand the above topic better:
- [Chris Morgan: Rust ownership, the hard way][1] _(written pre-[NLL][15]; borrow scopes are narrower today than the article describes, but the core ownership model still holds)_
- [Adolfo Ochagavía: You are holding it wrong][23]
- [Vikram Fugro: Beyond Pointers: How Rust outshines C++ with its Borrow Checker][30]
- [HashRust: A guide to closures in Rust][24]
- [Ludwig Stecher: Rusts Module System Explained][2]
- [Tristan Hume: Models of Generics and Metaprogramming: Go, Rust, Swift, D and More][3]
- [Jeff Anderson: Generics Demystified Part 1][4]
- [Jeff Anderson: Generics Demystified Part 2][5]
- [Bradford Hovinen: Demystifying trait generics in Rust][25]
- [Brandon Smith: Three Kinds of Polymorphism in Rust][6]
- [Jeremy Steward: C++ & Rust: Generics and Specialization][7]
- [cooscoos: &stress about &Strings][8]
- [Jimmy Hartzell: RAII: Compile-Time Memory Management in C++ and Rust][9]
- [Trait Drop][10]
- [Common Lifetime Misconception][11]
- [Visualizing Memory Layout][12]
- [Packages and crates (Rust wiki)][14]
- [Full list of available crates on Rust Playground][16]
- [Blanket impl definition][17]
- [Auto-trait definition][18]
- [Georgios Antonopoulos: Rust vs Common C++ Bugs][21]
- [Yurii Shymon: True Observer Pattern with Unsubscribe mechanism using Rust][22]


Additional:
- [Rust API guidline checklist][19]
- [Step-by-step instruction to start development in Rust][26]
- [Awesome collection of crates for productive development in Rust][27]
- [Awesome Collection of Materials to Learn Rust][28]

[Cargo]: https://github.com/rust-lang/cargo
[Cargo Book]: https://doc.rust-lang.org/cargo
[Rust]: https://www.rust-lang.org
[Rust Book]: https://doc.rust-lang.org/book
[Rust By Example]: https://doc.rust-lang.org/rust-by-example
[rustlings]: https://rustlings.cool

[1]: https://chrismorgan.info/blog/rust-ownership-the-hard-way
[2]: https://aloso.github.io/2021/03/28/module-system.html
[3]: https://thume.ca/2019/07/14/a-tour-of-metaprogramming-models-for-generics
[4]: https://web.archive.org/web/20220525213911/http://jeffa.io/rust_guide_generics_demystified_part_1
[5]: https://web.archive.org/web/20220328114028/https://jeffa.io/rust_guide_generics_demystified_part_2
[6]: https://www.brandons.me/blog/polymorphism-in-rust
[7]: https://www.tangramvision.com/blog/c-rust-generics-and-specialization#substitution-ordering--failures
[8]: https://web.archive.org/web/20251117032322/https://cooscoos.github.io/blog/stress-about-strings/
[9]: https://www.thecodedmessage.com/posts/raii
[10]: https://vojtechkral.github.io/blag/rust-drop-order/
[11]: https://github.com/pretzelhammer/rust-blog/blob/master/posts/common-rust-lifetime-misconceptions.md
[12]: https://youtu.be/7_o-YRxf_cc?si=gSVQ6wWSnr2le6rc
[14]: https://rustwiki.org/en/book/ch07-01-packages-and-crates.html
[15]: https://blog.rust-lang.org/2022/08/05/nll-by-default/
[16]: https://github.com/integer32llc/rust-playground/blob/master/compiler/base/Cargo.toml
[17]: https://doc.rust-lang.org/reference/glossary.html#blanket-implementation
[18]: https://doc.rust-lang.org/reference/special-types-and-traits.html#auto-traits
[19]: https://rust-lang.github.io/api-guidelines/checklist.html
[21]: https://geo-ant.github.io/blog/2022/common-cpp-errors-vs-rust
[22]: https://web.archive.org/web/20230319015854/https://ybnesm.github.io/blah/articles/true-observer-pattern-rust
[23]: https://ochagavia.nl/blog/you-are-holding-it-wrong
[24]: https://hashrust.com/blog/a-guide-to-closures-in-rust
[25]: https://gruebelinchen.wordpress.com/2023/06/06/demystifying-trait-generics-in-rust
[26]: https://github.com/rust-lang-ua/learn_rust_together/blob/master/introduction.md
[27]: https://github.com/rust-lang-ua/learn_rust_together/blob/master/toolbox_general.md
[28]: https://github.com/rust-lang-ua/learn_rust_together/blob/master/learn.md
[30]: https://dev.to/vikram2784/beyond-pointers-how-rust-outshines-c-with-its-borrow-checker-1mad
[31]: https://en.wikipedia.org/wiki/Memory_model_(programming)

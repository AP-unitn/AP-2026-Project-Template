# Purpose

This document defines common naming and formatting conventions for our
projects. The goal is to keep code readable, consistent, and easy to
maintain, regardless of who wrote it.



### 1. GENERAL RULES

---

* Use descriptive names that clearly express intent.
* Prefer clarity over excessively short names.
* Avoid meaningless names such as `data`, `temp`, `obj`, or `x`
  unless their meaning is obvious from the immediate context.
* Use English for identifiers, comments, and documentation.
* Follow the conventions of the language and framework being used.
* Be consistent with the existing codebase.
* Avoid unnecessary abbreviations.
* Do not encode implementation details in names unless they are
  relevant to the interface or intended behavior.

### 2. VARIABLES

---

* Use camelCase for local variables and function parameters.
* Use meaningful nouns for variables.
* Boolean variables should express a condition or state.

Examples:
let playerHealth: i32;
let filePath: String;
let isConnected: bool;
let hasPermission: bool;
let connectionCount: bool;

Avoid:
let ph: i32;
let fp: String;
let flag: bool;

Constants should use UPPER_SNAKE_CASE when they represent fixed
configuration values or compile-time constants.

Examples:
const let MAX_CONNECTIONS: u32 = 32;
const let GRAVITY: f64 = 9.81;

### 3. FUNCTIONS AND METHODS

---

* Use camelCase for functions and methods.
* Start function names with a verb when they perform an action.
* Use descriptive names that communicate the operation.
* Functions that return a value should make the returned information
  clear from their names when it is not otherwise obvious.
* Boolean-returning functions should generally use prefixes such as
  `is`, `has`, `can`, or `should`.
* Avoid abbreviations and vague names.

Examples:
createIsland();
askClue();
move();
shoot();
isDocked();
getHull();

Avoid:
doStuff();
process();
check();
func1();

Use consistent terminology across the project. If a function is
called `createIsland()`, avoid calling equivalent operations
`getHull()`, `askAlliance()`, and `checkMoveLegal()` without a
meaningful distinction.

### 4. CLASSES, STRUCTS, ENUMS, AND TYPES

---

Use PascalCase for class, struct, enum, and custom type names.

Examples:
struct Island;
enum checkMoveError;
struct Clue;

Type names should describe the concept they represent, not merely
their implementation.

Avoid generic names such as `Manager`, `Handler`, or `Processor`
unless the surrounding name provides enough context.


### 5. ENUMS AND ENUM VALUES

---

Use PascalCase for enum type names.

Use PascalCase for enum values when supported by the language
and consistent with the project's conventions.

Examples:
```
enum  GameState {
  MainMenu,
  Playing,
  Paused,
  GameOver
};
```

```
enum FileType {
  Html,
  Css,
  JavaScript,
  Json,
  Text
};
```

### 6. FILES AND DIRECTORIES

* Use names that describe the file's responsibility.
* Avoid vague names such as `stuff`, `misc`, or `helpers2`.
* Keep related files grouped into logical directories.
* Match filenames to their primary class or module where practical.
* Follow language-specific filename conventions.
* The name of the file should be the name of the struct / enum the it implements

### 7. PRIVATE MEMBERS AND ACCESSIBILITY

* All struct mumbers should be private
* Implement a getter and a setter for each member

### 8. PARAMETERS AND RETURN VALUES

---

* Parameter names should explain the role of each argument.
* Avoid single-letter parameter names except for simple mathematical
  expressions, short loops, or conventional generic type parameters.
* Avoid ambiguous parameter ordering when arguments have similar types.
* Prefer explicit types and clear return contracts.

Examples:
fn movePlayer(horizontalSpeed: f32,  verticalSpeed. f32) -> ();
let saveFile( filePath: String) -> bool;
let findUserById(int userId) -> i32;

Prefer `Result<T, E>` and `Option<T>` where appropriate.

### 9. LANGUAGE-SPECIFIC CONVENTIONS

--

- Use snake_case for variables, functions, methods, modules,
  and fields.
- Use PascalCase for structs, enums, traits, and type aliases.
- Use UPPER_SNAKE_CASE for constants and statics.
- Use descriptive variant names for enums.
- Prefer `Result<T, E>` for operations that can fail and
  `Option<T>` for values that may be absent.
- Use ownership and borrowing deliberately; avoid unnecessary
  cloning.

### 10. CODE FORMATTING
-------------------

before every commit, do cargo fmt --all


### 11. COMMENTS AND DOCUMENTATION
------------------------------

- Write comments in English.
- Explain why a non-obvious decision was made, not merely what
  the next line does.
- Keep comments accurate when code changes.
- Remove obsolete and redundant comments.
- Use documentation comments for public APIs where useful.
- Prefer self-explanatory code over excessive inline comments.

### 12. GENERAL DESIGN PRINCIPLES
-----------------------------

- Give each struct, enum, function, and module a clear responsibility.
- Avoid functions that perform unrelated operations.
- Avoid unnecessary abstractions and excessive indirection.
- Do not introduce design patterns without a concrete benefit.
- Prefer simple, explicit solutions over clever but difficult-to-read
  implementations.
- Avoid deeply nested conditionals when early returns improve clarity.
- Keep interfaces small and responsibilities well defined.
- Make resource ownership, error handling, and side effects explicit.
- Do not rewrite working code solely to match personal preferences
  when the existing implementation is consistent and readable.

### 13. COMMITS
--
* Commit messages should be complete and explain well what changes were done

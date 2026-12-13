# INNELI Language Specification
## 006 — Control Flow

**Specification ID:** INL-SPEC-006  
**Version:** 0.1.0  
**Status:** Draft  
**Category:** Language Design

---

# 1. Introduction

This specification defines control flow structures in the INNELI programming language.

Control flow determines the order in which program instructions are executed.

INNELI provides conditional execution, iteration, branching, pattern matching, and scoped execution blocks.

The compiler and runtime must implement predictable control flow semantics.

# 2. Control Flow Components

INNELI supports the following control flow components:

1. If statements.
2. Else statements.
3. Else-if statements.
4. While loops.
5. For loops.
6. Break statements.
7. Continue statements.
8. Return statements.
9. Match statements.
10. Nested control flow structures.

# 3. Conditional Statements

Conditional statements execute code based on Boolean expressions.

## 3.1 If Statement

Example:

```inneli
let age = 21

if age >= 18 {
    show("Adult")
}
```

The conditional block executes only when the condition evaluates to true.

Grammar:

```ebnf
if_statement =
    "if",
    expression,
    block_statement,
    [ else_clause ] ;

else_clause =
    "else",
    ( if_statement | block_statement ) ;
```

## 3.2 If-Else Statement

Example:

```inneli
let age = 16

if age >= 18 {
    show("Adult")
} else {
    show("Minor")
}
```

Exactly one of the conditional branches is executed.

## 3.3 Else-If Statement

Example:

```inneli
let marks = 85

if marks >= 90 {
    show("Grade A")
} else if marks >= 75 {
    show("Grade B")
} else if marks >= 50 {
    show("Grade C")
} else {
    show("Fail")
}
```

Conditions are evaluated from top to bottom.

Once a condition evaluates to true, the remaining branches are skipped.

## 3.4 Nested Conditional Statements

Conditional statements may contain other conditional statements.

Example:

```inneli
let age = 21
let verified = true

if age >= 18 {
    if verified {
        show("Access Granted")
    } else {
        show("Verification Required")
    }
} else {
    show("Access Denied")
}
```

The parser must correctly associate each else clause with its corresponding if statement.

# 4. Boolean Conditions

All conditional expressions must evaluate to Bool.

Valid:

```inneli
if age >= 18 {
    show("Eligible")
}
```

Invalid:

```inneli
if age {
    show("Eligible")
}
```

The compiler must reject non-Boolean conditions during semantic analysis.

# 5. While Loops

While loops repeatedly execute a block while a condition remains true.

Example:

```inneli
mut count = 1

while count <= 5 {
    show(count)
    count += 1
}
```

Grammar:

```ebnf
while_statement =
    "while",
    expression,
    block_statement ;
```

The condition is evaluated before every iteration.

If the condition evaluates to false initially, the loop body is not executed.

Conditions must evaluate to Bool.

# 6. For Loops

For loops iterate over supported iterable values.

Example:

```inneli
for number in 1..6 {
    show(number)
}
```

Grammar:

```ebnf
for_statement =
    "for",
    identifier,
    "in",
    expression,
    block_statement ;
```

The expression after the `in` keyword must produce a supported iterable value.

The iteration variable is scoped to the loop body.

# 7. Range Iteration

INNELI supports two range forms.

## 7.1 Exclusive Range

```inneli
for number in 0..5 {
    show(number)
}
```

Values:

```text
0
1
2
3
4
```

The ending value is excluded.

## 7.2 Inclusive Range

```inneli
for number in 0..=5 {
    show(number)
}
```

Values:

```text
0
1
2
3
4
5
```

The ending value is included.

Range endpoints must use compatible types.

Integer range overflow and boundary behavior must be defined by the runtime specification.

# 8. Array Iteration

INNELI supports iteration over arrays.

Example:

```inneli
let numbers = [10, 20, 30, 40]

for number in numbers {
    show(number)
}
```

The compiler must validate that the expression supports iteration.

The exact iteration and borrowing semantics will be defined in the ownership specification.

# 9. Nested Loops

Loops may contain other loops.

Example:

```inneli
for i in 1..4 {

    for j in 1..4 {

        show(i * j)

    }

}
```

Each loop maintains its own execution state.

Nested loop variables must follow their respective scope rules.

# 10. Break Statement

The break statement terminates the nearest enclosing loop.

Example:

```inneli
for number in 1..10 {

    if number == 5 {
        break
    }

    show(number)
}
```

The loop terminates immediately when break executes.

Using break outside a loop must produce a compile-time error.

Diagnostic:

```text
Control Flow Error: INL-FLOW-001

Break statement used outside a loop.
```

# 11. Continue Statement

The continue statement skips the remaining statements in the current loop iteration.

Example:

```inneli
for number in 1..6 {

    if number == 3 {
        continue
    }

    show(number)
}
```

The next iteration begins immediately.

Using continue outside a loop must produce a compile-time error.

# 12. Return Statement

The return statement terminates the current function and optionally returns a value.

Example:

```inneli
func add(a: Int, b: Int) -> Int {

    return a + b

}
```

Functions returning non-Void types must return a compatible value on every reachable execution path.

Invalid:

```inneli
func calculate() -> Int {

    if true {
        return 10
    }

}
```

The compiler must detect the missing return path unless it can prove that the missing path is unreachable.

# 13. Match Statements

INNELI supports pattern matching through the match statement.

Example:

```inneli
let status = 2

match status {

    1 => show("Pending"),
    2 => show("Active"),
    3 => show("Completed"),
    _ => show("Unknown")

}
```

Grammar:

```ebnf
match_statement =
    "match",
    expression,
    "{",
    { match_arm },
    "}" ;

match_arm =
    pattern,
    "=>",
    expression,
    [ "," ] ;
```

Supported pattern categories will include:

- Literal patterns.
- Identifier patterns.
- Wildcard patterns.
- Enum variant patterns.
- Tuple patterns.
- Range patterns.
- Destructuring patterns.

Advanced pattern categories will be implemented incrementally.

# 14. Pattern Exhaustiveness

The compiler must verify exhaustive matching where the matched type has a finite set of known variants.

Example:

```inneli
enum Status {
    Pending,
    Active,
    Completed
}

let status = Status.Pending

match status {
    Pending => show("Waiting"),
    Active => show("Running"),
    Completed => show("Finished")
}
```

If a required variant is missing, the compiler must report a non-exhaustive match diagnostic.

Wildcard patterns may be used when appropriate.

# 15. Variable Scope

INNELI uses lexical block scoping.

Variables declared inside a block are accessible only within that block and its nested scopes.

Example:

```inneli
func main() {

    let name = "Tushar"

    if true {

        let age = 21

        show(name)
        show(age)

    }

    show(name)

}
```

The variable age is not accessible outside the conditional block.

# 16. Variable Shadowing

INNELI must define explicit shadowing rules.

Initial policy:

- Inner scopes may shadow outer immutable bindings.
- Shadowing must not change the type or value of the outer binding.
- Mutable bindings must follow ownership and borrowing restrictions.
- Duplicate declarations within the same scope are prohibited.

Example:

```inneli
let value = 10

if true {
    let value = 20

    show(value)
}

show(value)
```

The inner declaration and outer declaration represent separate bindings.

# 17. Unreachable Code

The compiler should detect unreachable statements where control flow can be determined statically.

Example:

```inneli
func calculate() -> Int {

    return 10

    show("Unreachable")
}
```

The compiler should issue an unreachable-code warning.

Unreachable code diagnostics must not incorrectly reject valid programs where reachability cannot be established statically.

# 18. Infinite Loops

INNELI may support intentional infinite loops in a future language version.

The proposed syntax is:

```inneli
loop {
    show("Running")
}
```

The initial release may use:

```inneli
while true {
    show("Running")
}
```

Infinite loops are valid language constructs.

The compiler must not reject them merely because termination cannot be proven.

# 19. Control Flow and Function Boundaries

Break and continue statements must not cross function boundaries.

A function called from inside a loop cannot use break or continue to terminate the caller's loop.

Return statements always apply to the current function.

# 20. Runtime Requirements

The INNELI runtime must support:

- Conditional branching.
- Loop execution.
- Break handling.
- Continue handling.
- Function return handling.
- Range iteration.
- Iterator advancement.
- Runtime error propagation.

The bytecode compiler must generate instructions that preserve the specified control flow semantics.

# 21. Compiler Diagnostics

The compiler must detect:

- Non-Boolean conditions.
- Break outside loops.
- Continue outside loops.
- Missing return values.
- Missing return paths.
- Non-exhaustive match expressions.
- Invalid loop iterables.
- Invalid pattern matching.
- Unreachable statements.

Diagnostics must include source locations and actionable explanations.

# 22. Compatibility

Control flow behavior must remain consistent across compatible releases.

Changes to loop semantics, branch evaluation, or scope rules must be documented.

Automated compiler conformance tests must validate all supported control flow constructs.

# 23. Status

This document defines the initial control flow specification for INNELI 0.1.0.

The specification is a draft and requires validation through parser, semantic analyzer, bytecode compiler, and runtime implementations.
# INNELI Language Specification
## 010 — Object-Oriented Programming

**Specification ID:** INL-SPEC-010  
**Version:** 0.1.0  
**Status:** Draft  
**Category:** Language Architecture

---

# 1. Introduction

This specification defines the object-oriented programming model of the INNELI programming language.

INNELI will support object-oriented programming alongside procedural and functional programming.

The object-oriented system aims to provide reusable abstractions, encapsulation, extensibility, maintainability, and predictable object behavior.

The language will support classes, objects, properties, methods, constructors, interfaces, inheritance, and polymorphism.

# 2. Design Principles

The OOP system must follow these principles:

1. Clear and readable syntax.
2. Strong static typing.
3. Explicit visibility rules.
4. Safe object initialization.
5. Predictable inheritance behavior.
6. Interface-based abstraction.
7. Controlled object mutation.
8. Compatibility with ownership and borrowing.
9. Avoidance of unnecessary runtime overhead.
10. Support for composition as an alternative to inheritance.

# 3. Classes

A class defines the structure and behavior of objects.

A class may contain:

- Fields.
- Properties.
- Constructors.
- Methods.
- Static members.
- Nested types.
- Implemented interfaces.

Proposed syntax:

```inneli
class Student {
    let name: String
    let age: Int

    func introduce() {
        show("Hello, " + name)
    }
}
```

Class declarations must be checked by the semantic analyzer.

The compiler must validate member names, types, visibility, and inheritance relationships.

# 4. Objects

An object is an instance of a class.

Proposed object creation syntax:

```inneli
let student = Student {
    name: "Tushar",
    age: 21
}
```

The compiler must verify that the supplied fields and values match the class definition.

Object initialization must not expose partially initialized objects.

# 5. Constructors

Constructors initialize newly created objects.

Proposed syntax:

```inneli
class Student {
    let name: String
    let age: Int

    init(name: String, age: Int) {
        self.name = name
        self.age = age
    }
}
```

Constructor requirements:

- Constructors must initialize required fields.
- Constructors must respect field types.
- Constructors must not return arbitrary values.
- Object construction must fail if initialization requirements are not satisfied.
- Constructor visibility must follow access-control rules.

The exact relationship between `init` constructors and the proposed object literal syntax must be defined in the final grammar.

# 6. The Self Reference

The `self` keyword refers to the current object instance.

Example:

```inneli
class Student {
    let name: String

    func display() {
        show(self.name)
    }
}
```

The compiler must ensure that `self` is used only in valid instance contexts.

# 7. Properties and Fields

Fields store object data.

Properties provide controlled access to object data.

INNELI will distinguish between fields and properties in its type and member model.

Proposed property syntax:

```inneli
class Account {
    private mut balance: Float64

    pub func get_balance() -> Float64 {
        return balance
    }
}
```

Future versions may introduce getter and setter declarations.

Property access must respect mutability and visibility.

# 8. Methods

Methods are functions associated with a class.

Example:

```inneli
class Calculator {
    func add(a: Int, b: Int) -> Int {
        return a + b
    }
}
```

Method invocation:

```inneli
let calculator = Calculator {}

let result = calculator.add(10, 20)
```

Methods must follow the function specification and type-checking rules.

Instance methods receive an implicit current-instance context.

# 9. Encapsulation

Encapsulation controls access to internal object state.

INNELI will initially support:

- Public members.
- Private members.

Example:

```inneli
class Account {
    private mut balance: Float64

    pub func get_balance() -> Float64 {
        return balance
    }
}
```

Private members must not be accessible from unauthorized external contexts.

The compiler must enforce encapsulation during semantic analysis.

# 10. Access Modifiers

The initial access-control model will use:

## 10.1 Public

The `pub` modifier allows access from permitted external modules.

## 10.2 Private

The `private` modifier restricts access to the declaring scope according to the final visibility model.

Example:

```inneli
class User {
    pub let username: String
    private let password: String
}
```

Future versions may introduce protected and package-level visibility.

The relationship between class-private and module-private visibility must be formally specified before implementation.

# 11. Inheritance

INNELI will investigate single class inheritance.

A class may extend one parent class.

Proposed syntax:

```inneli
class Animal {
    func eat() {
        show("Animal is eating")
    }
}

class Dog extends Animal {
    func bark() {
        show("Dog is barking")
    }
}
```

The derived class inherits accessible members from its parent.

The compiler must detect:

- Invalid parent types.
- Circular inheritance.
- Inaccessible members.
- Invalid overrides.
- Incompatible method signatures.

Multiple class inheritance will not be supported initially.

# 12. Method Overriding

A derived class may replace an overridable parent method.

Proposed syntax:

```inneli
class Animal {
    open func sound() {
        show("Animal sound")
    }
}

class Dog extends Animal {
    override func sound() {
        show("Bark")
    }
}
```

Overriding must follow strict type compatibility rules.

The compiler must reject overriding methods that are not declared overridable.

The exact virtual dispatch behavior must be documented.

# 13. Polymorphism

Polymorphism allows different object types to be used through a shared abstraction.

Example:

```inneli
class Animal {
    open func sound() {
        show("Unknown sound")
    }
}

class Dog extends Animal {
    override func sound() {
        show("Bark")
    }
}

class Cat extends Animal {
    override func sound() {
        show("Meow")
    }
}
```

The runtime must dispatch virtual method calls to the correct implementation.

INNELI should also support interface-based polymorphism.

# 14. Abstract Classes

Abstract classes define incomplete base types.

They may contain abstract and implemented methods.

Proposed syntax:

```inneli
abstract class Shape {
    abstract func area() -> Float64
}
```

A concrete derived class must implement all required abstract members.

Abstract classes must not be instantiated directly.

This feature will be implemented after the basic class system.

# 15. Interfaces

Interfaces define behavioral contracts.

Proposed syntax:

```inneli
interface Drawable {
    func draw()
}
```

A class may implement an interface.

Example:

```inneli
class Circle implements Drawable {
    func draw() {
        show("Drawing Circle")
    }
}
```

The compiler must verify that all required interface members are implemented correctly.

Initial versions will prioritize interfaces without mutable instance state.

# 16. Multiple Interface Implementation

A class may implement multiple interfaces.

Example:

```inneli
interface Drawable {
    func draw()
}

interface Resizable {
    func resize()
}

class Image implements Drawable, Resizable {
    func draw() {
        show("Drawing image")
    }

    func resize() {
        show("Resizing image")
    }
}
```

Multiple interface implementation must not introduce ambiguous class inheritance.

# 17. Static Members

Static members belong to the class rather than an individual instance.

Proposed syntax:

```inneli
class MathUtils {
    static func square(value: Int) -> Int {
        return value * value
    }
}
```

Usage:

```inneli
let result = MathUtils.square(5)
```

Static members must be accessible through their declaring type according to visibility rules.

# 18. Final Classes and Methods

INNELI may support declarations that prohibit inheritance or overriding.

Proposed syntax:

```inneli
final class SecurityManager {
}
```

A final class cannot be extended.

A final method cannot be overridden.

These restrictions must be enforced during semantic analysis.

# 19. Composition

Composition allows objects to contain other objects.

INNELI encourages composition when inheritance is unnecessary.

Example:

```inneli
class Engine {
    func start() {
        show("Engine started")
    }
}

class Car {
    let engine: Engine

    func start() {
        engine.start()
    }
}
```

Composition must integrate with the ownership and borrowing model.

# 20. Generics and Classes

Classes may eventually support generic type parameters.

Proposed syntax:

```inneli
class Box<T> {
    let value: T
}
```

Generic class instantiation:

```inneli
let box = Box<Int> {
    value: 100
}
```

Generic constraints and type inference must follow the type-system specification.

# 21. Object Equality

INNELI must distinguish between value equality and identity equality.

Value equality compares object contents according to the applicable equality implementation.

Identity equality determines whether two references identify the same object.

The language must define the equality operators and associated traits or interfaces in a separate operator and standard-library specification.

# 22. Object Lifecycle

Object lifecycle includes:

1. Allocation.
2. Initialization.
3. Usage.
4. Destruction or cleanup.

Owned objects must follow the ownership model.

Managed objects must follow the managed heap and garbage collection model.

The language must not rely exclusively on garbage collection for deterministic resource cleanup.

# 23. Destructors and Cleanup

INNELI may support deterministic destruction for owned resources.

The exact destructor syntax and execution guarantees will be defined alongside the resource-management model.

Cleanup must not introduce unsafe access to already destroyed objects.

# 24. Memory Model Integration

Classes must integrate with the ownership and borrowing system.

The implementation must define:

- Whether class instances use reference semantics.
- How ownership is transferred.
- How references are borrowed.
- How mutable access is controlled.
- How object identity is represented.
- How managed class instances are allocated.

These decisions must be validated before the class model is frozen.

# 25. Runtime Representation

The runtime may use metadata for:

- Class identity.
- Instance layout.
- Method dispatch.
- Interface implementation.
- Type information.
- Object lifecycle.

The implementation should avoid unnecessary dynamic dispatch where static dispatch is sufficient.

# 26. Diagnostics

The compiler must report:

- Invalid class declarations.
- Missing required fields.
- Invalid constructor calls.
- Unknown members.
- Visibility violations.
- Invalid inheritance.
- Circular inheritance.
- Invalid method overrides.
- Missing interface implementations.
- Abstract class instantiation.
- Generic type mismatches.

Diagnostics must provide source locations and actionable explanations.

# 27. Implementation Priorities

Initial implementation:

- Basic classes.
- Object creation.
- Fields.
- Instance methods.
- Constructors.
- `self`.
- Public and private visibility.
- Basic semantic validation.

Later implementation:

- Inheritance.
- Method overriding.
- Virtual dispatch.
- Interfaces.
- Static members.
- Abstract classes.
- Generic classes.
- Advanced object lifecycle features.

# 28. Compatibility

Class layout, inheritance rules, member visibility, and dispatch behavior are part of the language contract.

Breaking changes must be documented and versioned.

The compiler must include class-system conformance and regression tests.

# 29. Status

This document defines the initial object-oriented programming architecture for INNELI 0.1.0.

The specification is a draft.

Class reference semantics, constructor behavior, inheritance, method dispatch, and object lifecycle must be validated through compiler and runtime prototypes before stable release.
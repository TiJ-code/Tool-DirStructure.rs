# Directory Structure Generator

A small command-line tool written in Rust for generating directory structures from an XML template.

The program asks for a root directory and list of modules. It then reads the directory structure defined in `template.xml` and creates the corresponding directories for every module.

The project is a Rust rewrite of my earlier C implementation using libxml2. You can find that here [[TiJ-code/Tool-DirStructure.c](https://github.com/TiJ-code/Tool-DirStructure.c)].

# Goal

The main goal of this project is to learn Rust.

Instead of starting with a completely new project, I decided to migrate one of my existing C tools to Rust. This gives me something small and useful to work on while learning the language and its ecosystem.

The Rust version should eventually provide the same functionality as the original C implementation, while giving me the opportunity to learn how common C operations can be implemented in Rust.

The XML handling will use `quick-xml` together with `serde`.

# Usage

```
./dir-structure
```

The program first asks for a root directory:

```
Root dir:
> ./example
```

It then asks for the modules that should be created:

```
Modules (exit: #END):
> core
> network
> client
> #END
```

The directory structure is defined in `template.xml`.

For example:
```xml
<dirs name="!ROOT/!MODULES">
    <dir name="src"/>
    <dir name="tests"/>
</dirs>
```

The `!ROOT` placeholder is replaced with the root directory, while `!MODULES` is replaced with the current module.

The example above would create:
```
example/
├── core/
│   ├── src/
│   └── tests/
├── network/
│   ├── src/
│   └── tests/
└── client/
    ├── src/
    └── tests/
```

# Building

Build the project using Cargo:

```
cargo build --release
```

The resulting executables can be found in:

```
target/release/dir-structure
```

# Dependencies

This project uses:

- `quick-xml` for XML parsing
- `serde` for deserializing the XML configuration

# License

This project is licensed under the [Apache-2.0 License](LICENSE).
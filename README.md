# Directory Structure Generator

A small command-line tool written in Rust for generating directory structures from an XML template.

The program asks for a root directory and list of modules. It then reads the directory structure defined in `template.xml` and creates the corresponding directories for every module.

The project is a Rust rewrite of my earlier C implementation using libxml2. You can find that here [[TiJ-code/Tool-DirStructure.c](https://github.com/TiJ-code/Tool-DirStructure.c)].

# Supported Versions

Support is provided for explicitly supported `major.minor.x` release lines. The currently supported versions are listed below:

> [!NOTE]
> **Supported versions**
> | Version | Supported |
> |---------|-----------|
> | `1.3.x` | x         |
> | `1.2.x` | x         |
> | `1.1.x` | x         |
> | `1.0.x` | x         |
> 
> Only release lines explicitly marked as supported receive bug fixes and backports.

# Bug Fixes

Bug fixes are backported to all affected supported versions, including across major and minor version boundaries.

For example, if a bug is introduced in `v1.2.0` and fixed in `v1.2.1`, the same bug fix will also be applied to older affected releases such as `v1.0.0` or `v1.0.1`, resulting in a corresponding `v1.0.2` release.

This means that bug fixes are not limited to the latest release line: all supported versions affected by a bug will receive the fix, regardless of major or minor version differences.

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

---

# Configuration

## Version 1

Version 1 templates support directory declarations:

```xml
<structure>
    <dirs name="!ROOT/!MODULES">
        <dir name="src"/>
        <dir name="test"/>
    </dirs>
</structure>
```
or optionally
```xml
<structure version="1">
    ...
</structure>
```

## Version 2

Version 2 templates support options inside an `<options>` element:

```xml
<structure version="2">
    <options>
        <option key="prefix.ordinal" value="true"/>
        <option key="prefix.ordinal.start" value="1"/>
        <option key="prefix.ordinal.format" value="!ORD_"/>
    </options>
    <dirs name="!ROOT/!MODULES">
        <dir name="src"/>
        <dir name="tests"/>
    </dirs>
</structure>
```

**Accepted options:**

| Key                     | Value type | Default | Description                                                                                       |
|-------------------------|------------|--------:|---------------------------------------------------------------------------------------------------|
| `prefix.ordinal`        | `bool`     | `false` | Enables or disables adding an ordinal prefix to each module directory name.                       |
| `prefix.ordinal.start`  | `usize`    |     `0` | Ordinal assigned to the first module. Each following module increments it by one.                 |
| `prefix.ordinal.format` | `String`   |  `!ORD` | Text prepended to the module name. The `!ORD` placeholder is replaced with that module's ordinal. |

With the example above, modules entered as `core`, `network`, and `client`
create directories named `1_core`, `2_network`, and `3_client`. If
`prefix.ordinal` is `false`, the ordinal format and start value have no effect.
Version 1 templates remain unchanged and do not use these options.

---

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

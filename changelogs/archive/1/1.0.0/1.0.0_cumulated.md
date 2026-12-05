## CLI
- added XML template support: the CLI reads template.xml and deserializes its directory layout using quick-xml and serde.
- added an interactive command-line flow to collect a root directory and module names, with #END marking the end of module input.
- added directory generation from the parsed template for each entered module, creating the module base path and its configured child directories.



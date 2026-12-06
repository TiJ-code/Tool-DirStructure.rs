use std::borrow::Cow;
use quick_xml::{
    de::from_str,
    events::{BytesStart, Event},
    Reader,
    XmlVersion,
};
use quick_xml::events::attributes::Attribute;
use serde::Deserialize;

const TEMPLATE_SCHEMA_1: &str = include_str!("../resources/template.1.schema");
const TEMPLATE_SCHEMA_2: &str = include_str!("../resources/template.2.schema");

#[derive(Debug, Deserialize)]
#[serde(rename = "structure-schema")]
pub struct Schema {
    root: RootDefinition,

    #[serde(rename = "element", default)]
    elements: Vec<ElementDefinition>,
}

#[derive(Debug, Deserialize)]
struct RootDefinition {
    #[serde(rename = "@name")]
    name: String,

    #[serde(rename = "@required")]
    required: bool,

    #[serde(rename = "attribute", default)]
    attributes: Vec<AttributeDefinition>,

    #[serde(rename = "child", default)]
    children: Vec<ChildDefinition>,
}

#[derive(Debug, Deserialize)]
struct ElementDefinition {
    #[serde(rename = "@name")]
    name: String,

    #[serde(rename = "@min")]
    min: usize,

    #[serde(rename = "@max")]
    max: String,

    #[serde(rename = "attribute", default)]
    attributes: Vec<AttributeDefinition>,

    #[serde(rename = "child", default)]
    children: Vec<ChildDefinition>,
}

#[derive(Debug, Deserialize)]
struct AttributeDefinition {
    #[serde(rename = "@name")]
    name: String,

    #[serde(rename = "@required")]
    required: bool,

    #[serde(rename = "@value")]
    value: Option<String>,

    #[serde(rename = "enumerate", default)]
    enumerated_values: Vec<EnumeratedValue>,
}

#[derive(Debug, Deserialize)]
struct EnumeratedValue {
    #[serde(rename = "@value")]
    value: String,
}

#[derive(Debug, Deserialize)]
struct ChildDefinition {
    #[serde(rename = "@name")]
    name: String,

    #[serde(rename = "@min")]
    min: usize,

    #[serde(rename = "@max")]
    max: String,
}

fn parse_max(value: &str) -> Result<usize, String> {
    return if value == "unlimited" {
        Ok(usize::MAX)
    } else {
        value.parse::<usize>().map_err(|_| format!("Invalid maximum value: {value}"))
    };
}

impl ChildDefinition {
    fn max(&self) -> Result<usize, String> {
        return parse_max(&self.max);
    }
}

impl ElementDefinition {
    fn max(&self) -> Result<usize, String> {
        return parse_max(&self.max);
    }
}

#[derive(Debug)]
struct XmlNode {
    name: String,
    attributes: Vec<(String, String)>,
    children: Vec<XmlNode>,
}

pub fn validate(xml: &str) -> Result<(), String> {
    let version: u32 = read_version(xml)?;

    let schema: Schema = load_schema(version)?;

    validate_schema(&schema)?;

    let mut root: XmlNode = parse_xml(xml)?;

    validate_root(&mut root, &schema)?;

    return Ok(());
}

fn read_version(xml: &str) -> Result<u32, String> {
    let mut reader: Reader<&[u8]> = Reader::from_str(xml);

    loop {
        match (&mut reader).read_event() {
            Ok(Event::Start(element)) => {
                let version: String = get_attribute_optional(&element, "version")?
                    .unwrap_or_else(|| "1".to_string());

                return version
                    .parse::<u32>()
                    .map_err(|_| {
                        format!("Invalid template version: {version}")
                    });
            }

            Ok(Event::Empty(element)) => {
                let version = get_attribute_optional(&element, "version")?
                    .unwrap_or_else(|| "1".to_string());

                return version
                    .parse::<u32>()
                    .map_err(|_| {
                        format!("Invalid template version: {version}")
                    });
            }

            Ok(Event::Eof) => {
                return Err("Template is empty".into());
            }

            Ok(_) => {}

            Err(error) => {
                return Err(format!(
                    "Failed to parse template: {error}"
                ));
            }
        }
    }
}

fn load_schema(version: u32) -> Result<Schema, String> {
    let xml: &str = match version {
        1 => TEMPLATE_SCHEMA_1,
        2 => TEMPLATE_SCHEMA_2,

        _ => {
            return Err(format!(
                "No schema exists for version {version}"
            ));
        }
    };

    return from_str(xml).map_err(|error| {
        format!("Failed to parse schema: {error}")
    });
}

fn validate_schema(schema: &Schema) -> Result<(), String> {
    if schema.root.name.is_empty() {
        return Err(
            "Schema root must not be empty".into()
        );
    }

    if !schema.root.required {
        return Err(
            "Schema root must be required".into()
        );
    }

    validate_attributes(&schema.root.attributes)?;

    validate_children(
        &schema.root.children,
        schema,
    )?;

    let mut names: Vec<String> = Vec::new();

    for element in &schema.elements {
        if element.name.is_empty() {
            return Err(
                "Schema element name must not be empty".into()
            );
        }

        if names.contains(&element.name) {
            return Err(format!(
                "Duplicate element definition: {}",
                element.name
            ));
        }

        (&mut names).push(element.name.clone());

        let max: usize = element.max()?;

        if element.min > max {
            return Err(format!(
                "Invalid occurrence for element '{}': min > max",
                element.name
            ));
        }

        validate_attributes(&element.attributes)?;

        validate_children(
            &element.children,
            schema,
        )?;
    }

    return Ok(());
}

fn validate_attributes(attributes: &[AttributeDefinition]) -> Result<(), String> {
    let mut names: Vec<String> = Vec::new();

    for attribute in attributes {
        if attribute.name.is_empty() {
            return Err(
                "Schema attribute name must not be empty".into()
            );
        }

        if names.contains(&attribute.name) {
            return Err(format!(
                "Duplicate attribute definition: {}",
                attribute.name
            ));
        }

        (&mut names).push(attribute.name.clone());

        if attribute.value.is_some() && !attribute.enumerated_values.is_empty() {
            return Err(format!(
                "Schema attribute '{}' cannot have both a fixed value and enumerated values",
                attribute.name
            ));
        }

        let mut values: Vec<&str> = Vec::new();

        for enumerated_value in &attribute.enumerated_values {
            if enumerated_value.value.is_empty() {
                return Err(format!(
                    "Schema attribute '{}' has an empty enumerated value",
                    attribute.name
                ));
            }

            if values.contains(&enumerated_value.value.as_str()) {
                return Err(format!(
                    "Schema attribute '{}' has duplicate enumerated value '{}'",
                    attribute.name,
                    enumerated_value.value
                ));
            }

            values.push(&enumerated_value.value);
        }
    }

    return Ok(());
}

fn validate_children(children: &[ChildDefinition], schema: &Schema) -> Result<(), String> {
    let mut names: Vec<String> = Vec::new();

    for child in children {
        if child.name.is_empty() {
            return Err(
                "Schema child name must not be empty".into()
            );
        }

        let max: usize = child.max()?;

        if child.min > max {
            return Err(format!(
                "Invalid occurrence for child '{}': min > max",
                child.name
            ));
        }

        if names.contains(&child.name) {
            return Err(format!(
                "Duplicate child definition: {}",
                child.name
            ));
        }

        (&mut names).push(child.name.clone());

        if !schema
            .elements
            .iter()
            .any(|element: &ElementDefinition| element.name == child.name)
        {
            return Err(format!(
                "Child '{}' has no corresponding element definition",
                child.name
            ));
        }
    }

    return Ok(());
}

fn parse_xml(xml: &str) -> Result<XmlNode, String> {
    let mut reader: Reader<&[u8]> = Reader::from_str(xml);

    let mut stack: Vec<XmlNode> = Vec::new();
    let mut root: Option<XmlNode> = None;

    loop {
        match (&mut reader).read_event() {
            Ok(Event::Start(element)) => {
                let node: XmlNode = create_node(&element)?;

                (&mut stack).push(node);
            }

            Ok(Event::Empty(element)) => {
                let node: XmlNode = create_node(&element)?;

                if let Some(parent) = (&mut *stack).last_mut() {
                    (&mut parent.children).push(node);
                } else {
                    if root.is_some() {
                        return Err(
                            "Multiple root elements found".into()
                        );
                    }

                    root = Some(node);
                }
            }

            Ok(Event::End(_)) => {
                let node: XmlNode = (&mut stack)
                    .pop()
                    .ok_or("Unexpected closing element")?;

                if let Some(parent) = (&mut *stack).last_mut() {
                    (&mut parent.children).push(node);
                } else {
                    if root.is_some() {
                        return Err(
                            "Multiple root elements found".into()
                        );
                    }

                    root = Some(node);
                }
            }

            Ok(Event::Eof) => {
                break;
            }

            Ok(_) => {}

            Err(error) => {
                return Err(format!(
                    "Failed to parse template: {error}"
                ));
            }
        }
    }

    return root.ok_or_else(|| "Template is empty".into());
}

fn create_node(element: &BytesStart<'_>) -> Result<XmlNode, String> {
    let name: String = String::from_utf8_lossy(
        element.name().as_ref().as_ref(),
    )
        .into_owned();

    let mut attributes = Vec::new();

    for attribute in element.attributes() {
        let attribute: Attribute = attribute
            .map_err(|error| error.to_string())?;

        let name: String = String::from_utf8_lossy(attribute.key.as_ref().as_ref()).into_owned();

        let value: String = attribute
            .normalized_value(XmlVersion::Implicit1_0)
            .map_err(|error| error.to_string())?
            .into_owned();

        (&mut attributes).push((name, value));
    }

    return Ok(XmlNode {
        name,
        attributes,
        children: Vec::new(),
    });
}

fn validate_root(node: &mut XmlNode, schema: &Schema) -> Result<(), String> {
    if node.name != schema.root.name {
        return Err(format!(
            "Expected root element <{}>, found <{}>",
            schema.root.name,
            node.name
        ));
    }

    apply_attribute_defaults(node, &schema.root.attributes);
    validate_node_attributes(
        node,
        &schema.root.attributes,
    )?;

    return validate_node_children(
        node,
        &schema.root.children,
        schema,
    );
}

fn validate_node(node: &mut XmlNode, definition: &ElementDefinition, schema: &Schema) -> Result<(), String> {
    apply_attribute_defaults(node, &definition.attributes);
    validate_node_attributes(
        node,
        &definition.attributes,
    )?;

    return validate_node_children(
        node,
        &definition.children,
        schema,
    );
}

fn apply_attribute_defaults(node: &mut XmlNode, definitions: &[AttributeDefinition]) {
    for definition in definitions {
        if !definition.required
            && let Some(value) = &definition.value
            && !node.attributes.iter().any(|(name, _)| name == &definition.name)
        {
            node.attributes.push((definition.name.clone(), value.clone()));
        }
    }
}

fn validate_node_attributes(node: &XmlNode, definitions: &[AttributeDefinition]) -> Result<(), String> {
    for (name, value) in &node.attributes {
        let definition = definitions
            .iter()
            .find(|definition| {
                definition.name == *name
            });

        let Some(definition) = definition else {
            return Err(format!(
                "Unknown attribute '{}' on <{}>",
                name,
                node.name
            ));
        };

        if !definition.enumerated_values.is_empty() {
            if !definition
                .enumerated_values
                .iter()
                .any(|enumerated_value| enumerated_value.value == *value)
            {
                let allowed_values: Vec<&str> = definition
                    .enumerated_values
                    .iter()
                    .map(|enumerated_value| enumerated_value.value.as_str())
                    .collect();

                return Err(format!(
                    "Attribute '{}' on <{}> must be one of [{}], found '{}'",
                    name,
                    node.name,
                    allowed_values.join(", "),
                    value
                ));
            }
        } else if let Some(expected) = &definition.value {
            if value != expected {
                return Err(format!(
                    "Attribute '{}' on <{}> must have value '{}', found '{}'",
                    name,
                    node.name,
                    expected,
                    value
                ));
            }
        }
    }

    for definition in definitions {
        let exists: bool = node
            .attributes
            .iter()
            .any(|(name, _)| {
                name == &definition.name
            });

        if definition.required && !exists {
            return Err(format!(
                "Missing required attribute '{}' on <{}>",
                definition.name,
                node.name
            ));
        }
    }

    return Ok(());
}

fn validate_node_children(node: &mut XmlNode, definitions: &[ChildDefinition], schema: &Schema) -> Result<(), String> {
    for child in &mut node.children {
        let Some(_definition) = definitions
            .iter()
            .find(|definition| {
                definition.name == child.name
            })
        else {
            return Err(format!(
                "Unexpected child <{}> inside <{}>",
                child.name,
                node.name
            ));
        };

        let element: &ElementDefinition = schema
            .elements
            .iter()
            .find(|element| {
                element.name == child.name
            })
            .ok_or_else(|| {
                format!(
                    "No element definition for <{}>",
                    child.name
                )
            })?;

        validate_node(
            child,
            element,
            schema,
        )?;
    }

    for definition in definitions {
        let count: usize = node
            .children
            .iter()
            .filter(|child| {
                child.name == definition.name
            })
            .count();

        let max: usize = definition.max()?;

        if count < definition.min {
            return Err(format!(
                "Element <{}> requires at least {} <{}> child element(s), found {}",
                node.name,
                definition.min,
                definition.name,
                count
            ));
        }

        if count > max {
            return Err(format!(
                "Element <{}> allows at most {} <{}> child element(s), found {}",
                node.name,
                max,
                definition.name,
                count
            ));
        }
    }

    return Ok(());
}

fn get_attribute_optional(element: &BytesStart<'_>, name: &str) -> Result<Option<String>, String> {
    for attribute in element.attributes() {
        let attribute: Attribute = attribute
            .map_err(|error| error.to_string())?;

        let attribute_name: Cow<str> =
            String::from_utf8_lossy(
                attribute.key.as_ref().as_ref(),
            );

        if attribute_name == name {
            return attribute
                .normalized_value(XmlVersion::Implicit1_0)
                .map_err(|error| error.to_string())
                .map(|value| Some(value.into_owned()));
        }
    }

    return Ok(None);
}
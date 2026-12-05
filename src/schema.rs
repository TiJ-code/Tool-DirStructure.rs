use quick_xml::{
    de::from_str,
    events::{BytesStart, Event},
    Reader,
};
use serde::Deserialize;

const TEMPLATE_SCHEMA_1: &str = include_str!("../resources/template.1.schema");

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
    }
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
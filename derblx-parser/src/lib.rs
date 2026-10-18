pub mod rbxl_binary;

pub use rbxl_binary::{
    decompress_lz4_block, is_rbxl_binary, parse_rbxl_bytes, serialize_rbxl_bytes, RBXL_MAGIC_HEADER,
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RbxlxDocument {
    pub version: u32,
    pub items: Vec<ParsedInstance>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ParsedInstance {
    pub class_name: String,
    pub referent: Option<String>,
    pub properties: HashMap<String, ParsedProperty>,
    pub children: Vec<ParsedInstance>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ParsedProperty {
    String(String),
    ProtectedString(String),
    Bool(bool),
    Int(i64),
    Float(f64),
    UDim {
        scale: f32,
        offset: i32,
    },
    UDim2 {
        xs: f32,
        xo: i32,
        ys: f32,
        yo: i32,
    },
    Vector2(f32, f32),
    Vector3(f32, f32, f32),
    Color3(f32, f32, f32),
    BrickColor(i32),
    NumberRange(f32, f32),
    PhysicalProperties {
        custom: bool,
        density: f32,
        friction: f32,
        elasticity: f32,
        friction_weight: f32,
        elasticity_weight: f32,
    },
    CFrame {
        position: (f32, f32, f32),
        rotation: [f32; 9],
    },
    Token(i32),
    Ref(String),
}

impl ParsedInstance {
    pub fn name(&self) -> &str {
        match self.properties.get("Name") {
            Some(ParsedProperty::String(s)) => s.as_str(),
            _ => self.class_name.as_str(),
        }
    }
}

pub struct RbxlxParser;

impl RbxlxParser {
    /// Parses either a binary `.rbxl`/`.rbxm` file (`<roblox!\x89\xff\r\n\x1a\n`) or an XML `.rbxlx`/`.rbxmx` file.
    pub fn parse_file<P: AsRef<Path>>(path: P) -> Result<RbxlxDocument, String> {
        let bytes = fs::read(path.as_ref())
            .map_err(|e| format!("Failed to read place file {:?}: {e}", path.as_ref()))?;
        Self::parse_bytes(&bytes)
    }

    /// Parses raw bytes as either binary `.rbxl` (if starting with `<roblox!`) or UTF-8 XML `.rbxlx`.
    pub fn parse_bytes(bytes: &[u8]) -> Result<RbxlxDocument, String> {
        if is_rbxl_binary(bytes) {
            parse_rbxl_bytes(bytes)
        } else {
            let xml = std::str::from_utf8(bytes)
                .map_err(|e| format!("Invalid UTF-8 in .rbxlx XML document: {e}"))?;
            Self::parse_str(xml)
        }
    }

    pub fn parse_str(xml: &str) -> Result<RbxlxDocument, String> {
        let trimmed = xml.trim();
        if !trimmed.contains("<roblox") {
            return Err("Invalid .rbxlx document: missing <roblox> root element".to_string());
        }
        let version = extract_attr(trimmed, "roblox", "version")
            .and_then(|v| v.parse::<u32>().ok())
            .unwrap_or(4);

        let items = parse_items_block(trimmed)?;
        Ok(RbxlxDocument { version, items })
    }

    /// Serializes an `RbxlxDocument` into Roblox's binary `.rbxl` format.
    pub fn to_rbxl_bytes(doc: &RbxlxDocument) -> Vec<u8> {
        serialize_rbxl_bytes(doc)
    }

    /// Writes an `RbxlxDocument` to disk as a binary `.rbxl` file.
    pub fn save_rbxl_file<P: AsRef<Path>>(doc: &RbxlxDocument, path: P) -> Result<(), String> {
        let bytes = serialize_rbxl_bytes(doc);
        fs::write(path.as_ref(), bytes)
            .map_err(|e| format!("Failed to write .rbxl file {:?}: {e}", path.as_ref()))
    }
}

fn extract_attr(xml: &str, tag: &str, attr: &str) -> Option<String> {
    let pattern = format!("<{}", tag);
    let start = xml.find(&pattern)?;
    let rest = &xml[start..];
    let tag_end = rest.find('>')?;
    let header = &rest[..tag_end];
    let attr_pat = format!("{}=\"", attr);
    let attr_start = header.find(&attr_pat)? + attr_pat.len();
    let after = &header[attr_start..];
    let attr_end = after.find('"')?;
    Some(after[..attr_end].to_string())
}

fn parse_items_block(xml: &str) -> Result<Vec<ParsedInstance>, String> {
    let mut items = Vec::new();
    let mut cursor = 0;
    let bytes = xml.as_bytes();

    while let Some(rel_pos) = xml[cursor..].find("<Item") {
        let item_start = cursor + rel_pos;
        let next_char = bytes.get(item_start + 5).copied().unwrap_or(b' ');
        if next_char != b' '
            && next_char != b'>'
            && next_char != b'\t'
            && next_char != b'\r'
            && next_char != b'\n'
        {
            cursor = item_start + 5;
            continue;
        }
        let (inst, next_idx) = parse_single_item(xml, item_start)?;
        items.push(inst);
        cursor = next_idx;
    }

    Ok(items)
}

fn parse_single_item(xml: &str, start_idx: usize) -> Result<(ParsedInstance, usize), String> {
    let slice = &xml[start_idx..];
    let header_end = slice
        .find('>')
        .ok_or_else(|| "Malformed <Item> tag".to_string())?;
    let header = &slice[..=header_end];

    let class_name =
        extract_attr(header, "Item", "class").unwrap_or_else(|| "Instance".to_string());
    let referent = extract_attr(header, "Item", "referent");

    if header.ends_with("/>") {
        return Ok((
            ParsedInstance {
                class_name,
                referent,
                properties: HashMap::new(),
                children: Vec::new(),
            },
            start_idx + header_end + 1,
        ));
    }

    let mut depth = 1usize;
    let mut scan = start_idx + header_end + 1;
    let mut item_end_open = None;

    while scan < xml.len() {
        let rest = &xml[scan..];
        let next_open = rest.find("<Item");
        let next_close = rest.find("</Item>");

        match (next_open, next_close) {
            (Some(o), Some(c)) if o < c => {
                let abs_o = scan + o;
                let ch = xml.as_bytes().get(abs_o + 5).copied().unwrap_or(b' ');
                if ch == b' ' || ch == b'>' || ch == b'\t' || ch == b'\n' || ch == b'\r' {
                    if let Some(he) = xml[abs_o..].find('>') {
                        if !xml[abs_o..=abs_o + he].ends_with("/>") {
                            depth += 1;
                        }
                        scan = abs_o + he + 1;
                        continue;
                    }
                }
                scan = abs_o + 5;
            }
            (_, Some(c)) => {
                let abs_c = scan + c;
                depth -= 1;
                if depth == 0 {
                    item_end_open = Some(abs_c);
                    break;
                }
                scan = abs_c + "</Item>".len();
            }
            _ => break,
        }
    }

    let close_pos =
        item_end_open.ok_or_else(|| format!("Unclosed <Item class=\"{}\">", class_name))?;
    let body = &xml[start_idx + header_end + 1..close_pos];

    let first_child_item = body.find("<Item").unwrap_or(body.len());
    let props_region = &body[..first_child_item];
    let properties = if let (Some(ps), Some(pe)) = (
        props_region.find("<Properties>"),
        props_region.find("</Properties>"),
    ) {
        parse_properties_block(&props_region[ps + "<Properties>".len()..pe])
    } else {
        HashMap::new()
    };

    let mut children = Vec::new();
    let mut child_cursor = 0;
    while let Some(rel) = body[child_cursor..].find("<Item") {
        let abs = child_cursor + rel;
        let ch = body.as_bytes().get(abs + 5).copied().unwrap_or(b' ');
        if ch != b' ' && ch != b'>' && ch != b'\t' && ch != b'\n' && ch != b'\r' {
            child_cursor = abs + 5;
            continue;
        }
        let (child, next_c) = parse_single_item(body, abs)?;
        children.push(child);
        child_cursor = next_c;
    }

    Ok((
        ParsedInstance {
            class_name,
            referent,
            properties,
            children,
        },
        close_pos + "</Item>".len(),
    ))
}

fn parse_properties_block(block: &str) -> HashMap<String, ParsedProperty> {
    let mut map = HashMap::new();
    let mut cursor = 0;

    while let Some(open_lt) = block[cursor..].find('<') {
        let tag_start = cursor + open_lt;
        let rest = &block[tag_start..];
        if rest.starts_with("<!--") {
            if let Some(end_c) = rest.find("-->") {
                cursor = tag_start + end_c + 3;
                continue;
            }
            break;
        }
        if rest.starts_with("</") {
            if let Some(gt) = rest.find('>') {
                cursor = tag_start + gt + 1;
                continue;
            }
            break;
        }
        let Some(gt) = rest.find('>') else {
            break;
        };
        let header = &rest[1..gt];
        if header.ends_with('/') {
            cursor = tag_start + gt + 1;
            continue;
        }
        let tag_type = header.split_whitespace().next().unwrap_or("");
        let prop_name = extract_attr(&rest[..=gt], tag_type, "name");
        let close_tag = format!("</{}>", tag_type);
        let Some(close_rel) = rest[gt + 1..].find(&close_tag) else {
            cursor = tag_start + gt + 1;
            continue;
        };
        let inner = rest[gt + 1..gt + 1 + close_rel].trim();

        if let Some(name) = prop_name {
            if let Some(parsed) = parse_single_property(tag_type, inner) {
                map.insert(name, parsed);
            }
        }

        cursor = tag_start + gt + 1 + close_rel + close_tag.len();
    }

    map
}

fn extract_subtag(inner: &str, tag: &str) -> Option<String> {
    let open = format!("<{}>", tag);
    let close = format!("</{}>", tag);
    let s = inner.find(&open)? + open.len();
    let e = inner[s..].find(&close)? + s;
    Some(inner[s..e].trim().to_string())
}

fn parse_single_property(tag_type: &str, inner: &str) -> Option<ParsedProperty> {
    match tag_type {
        "string" | "Content" => {
            if let Some(url) = extract_subtag(inner, "url") {
                Some(ParsedProperty::String(unescape_xml(&url)))
            } else {
                Some(ParsedProperty::String(unescape_xml(inner)))
            }
        }
        "ProtectedString" => {
            let clean = if let Some(cdata) = inner.strip_prefix("<![CDATA[") {
                cdata.strip_suffix("]]>").unwrap_or(cdata).to_string()
            } else {
                unescape_xml(inner)
            };
            Some(ParsedProperty::ProtectedString(clean))
        }
        "bool" => Some(ParsedProperty::Bool(inner.eq_ignore_ascii_case("true"))),
        "int" | "int64" => inner.parse::<i64>().ok().map(ParsedProperty::Int),
        "float" | "double" => inner.parse::<f64>().ok().map(ParsedProperty::Float),
        "token" => inner.parse::<i32>().ok().map(ParsedProperty::Token),
        "BrickColor" => inner.parse::<i32>().ok().map(ParsedProperty::BrickColor),
        "Ref" => Some(ParsedProperty::Ref(inner.to_string())),
        "UDim" => {
            let scale = extract_subtag(inner, "S")?.parse::<f32>().ok()?;
            let offset = extract_subtag(inner, "O")?.parse::<i32>().ok()?;
            Some(ParsedProperty::UDim { scale, offset })
        }
        "UDim2" => {
            let xs = extract_subtag(inner, "XS")?.parse::<f32>().ok()?;
            let xo = extract_subtag(inner, "XO")?.parse::<i32>().ok()?;
            let ys = extract_subtag(inner, "YS")?.parse::<f32>().ok()?;
            let yo = extract_subtag(inner, "YO")?.parse::<i32>().ok()?;
            Some(ParsedProperty::UDim2 { xs, xo, ys, yo })
        }
        "Vector2" => {
            let x = extract_subtag(inner, "X")?.parse::<f32>().ok()?;
            let y = extract_subtag(inner, "Y")?.parse::<f32>().ok()?;
            Some(ParsedProperty::Vector2(x, y))
        }
        "Vector3" => {
            let x = extract_subtag(inner, "X")?.parse::<f32>().ok()?;
            let y = extract_subtag(inner, "Y")?.parse::<f32>().ok()?;
            let z = extract_subtag(inner, "Z")?.parse::<f32>().ok()?;
            Some(ParsedProperty::Vector3(x, y, z))
        }
        "Color3" | "Color3uint8" => {
            if let (Some(r), Some(g), Some(b)) = (
                extract_subtag(inner, "R"),
                extract_subtag(inner, "G"),
                extract_subtag(inner, "B"),
            ) {
                let mut rf = r.parse::<f32>().unwrap_or(0.0);
                let mut gf = g.parse::<f32>().unwrap_or(0.0);
                let mut bf = b.parse::<f32>().unwrap_or(0.0);
                if rf > 1.0 || gf > 1.0 || bf > 1.0 {
                    rf /= 255.0;
                    gf /= 255.0;
                    bf /= 255.0;
                }
                Some(ParsedProperty::Color3(rf, gf, bf))
            } else {
                let packed = inner.parse::<u64>().ok()? as u32;
                let r = ((packed >> 16) & 0xFF) as f32 / 255.0;
                let g = ((packed >> 8) & 0xFF) as f32 / 255.0;
                let b = (packed & 0xFF) as f32 / 255.0;
                Some(ParsedProperty::Color3(r, g, b))
            }
        }
        "NumberRange" => {
            let mut parts = inner.split_whitespace();
            let min = parts.next()?.parse::<f32>().ok()?;
            let max = parts.next().and_then(|s| s.parse::<f32>().ok()).unwrap_or(min);
            Some(ParsedProperty::NumberRange(min, max))
        }
        "PhysicalProperties" => {
            let custom = extract_subtag(inner, "CustomPhysics")
                .map(|s| s.eq_ignore_ascii_case("true"))
                .unwrap_or(false);
            let density = extract_subtag(inner, "Density")
                .and_then(|s| s.parse::<f32>().ok())
                .unwrap_or(0.7);
            let friction = extract_subtag(inner, "Friction")
                .and_then(|s| s.parse::<f32>().ok())
                .unwrap_or(0.3);
            let elasticity = extract_subtag(inner, "Elasticity")
                .and_then(|s| s.parse::<f32>().ok())
                .unwrap_or(0.5);
            let friction_weight = extract_subtag(inner, "FrictionWeight")
                .and_then(|s| s.parse::<f32>().ok())
                .unwrap_or(1.0);
            let elasticity_weight = extract_subtag(inner, "ElasticityWeight")
                .and_then(|s| s.parse::<f32>().ok())
                .unwrap_or(1.0);
            Some(ParsedProperty::PhysicalProperties {
                custom,
                density,
                friction,
                elasticity,
                friction_weight,
                elasticity_weight,
            })
        }
        "CoordinateFrame" => {
            let x = extract_subtag(inner, "X")?.parse::<f32>().ok()?;
            let y = extract_subtag(inner, "Y")?.parse::<f32>().ok()?;
            let z = extract_subtag(inner, "Z")?.parse::<f32>().ok()?;
            let r00 = extract_subtag(inner, "R00")
                .and_then(|v| v.parse().ok())
                .unwrap_or(1.0);
            let r01 = extract_subtag(inner, "R01")
                .and_then(|v| v.parse().ok())
                .unwrap_or(0.0);
            let r02 = extract_subtag(inner, "R02")
                .and_then(|v| v.parse().ok())
                .unwrap_or(0.0);
            let r10 = extract_subtag(inner, "R10")
                .and_then(|v| v.parse().ok())
                .unwrap_or(0.0);
            let r11 = extract_subtag(inner, "R11")
                .and_then(|v| v.parse().ok())
                .unwrap_or(1.0);
            let r12 = extract_subtag(inner, "R12")
                .and_then(|v| v.parse().ok())
                .unwrap_or(0.0);
            let r20 = extract_subtag(inner, "R20")
                .and_then(|v| v.parse().ok())
                .unwrap_or(0.0);
            let r21 = extract_subtag(inner, "R21")
                .and_then(|v| v.parse().ok())
                .unwrap_or(0.0);
            let r22 = extract_subtag(inner, "R22")
                .and_then(|v| v.parse().ok())
                .unwrap_or(1.0);
            Some(ParsedProperty::CFrame {
                position: (x, y, z),
                rotation: [r00, r01, r02, r10, r11, r12, r20, r21, r22],
            })
        }
        _ => None,
    }
}

fn unescape_xml(s: &str) -> String {
    s.replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_rbxlx() {
        let sample = r#"
        <roblox version="4">
            <Item class="Workspace" referent="RBX0">
                <Properties>
                    <string name="Name">Workspace</string>
                    <float name="Gravity">196.2</float>
                </Properties>
                <Item class="Part" referent="RBX1">
                    <Properties>
                        <string name="Name">Baseplate</string>
                        <bool name="Anchored">true</bool>
                        <Vector3 name="Size"><X>512</X><Y>20</Y><Z>512</Z></Vector3>
                        <Color3uint8 name="Color3uint8">4284702562</Color3uint8>
                        <token name="Material">256</token>
                    </Properties>
                </Item>
            </Item>
            <Item class="StarterGui" referent="RBX2">
                <Item class="ScreenGui" referent="RBX3">
                    <Item class="Frame" referent="RBX4">
                        <Properties>
                            <UDim2 name="Size"><XS>0.5</XS><XO>100</XO><YS>0.0</YS><YO>50</YO></UDim2>
                        </Properties>
                    </Item>
                </Item>
            </Item>
        </roblox>
        "#;
        let doc = RbxlxParser::parse_str(sample).unwrap();
        assert_eq!(doc.version, 4);
        assert_eq!(doc.items.len(), 2);
        assert_eq!(doc.items[0].class_name, "Workspace");
        assert_eq!(doc.items[0].children.len(), 1);
        assert_eq!(doc.items[0].children[0].name(), "Baseplate");
        assert_eq!(
            doc.items[1].children[0].children[0].properties.get("Size"),
            Some(&ParsedProperty::UDim2 {
                xs: 0.5,
                xo: 100,
                ys: 0.0,
                yo: 50
            })
        );

        // Verify binary .rbxl round-trip (serialize -> parse_bytes)
        let rbxl_bytes = RbxlxParser::to_rbxl_bytes(&doc);
        assert!(is_rbxl_binary(&rbxl_bytes));
        let parsed_rbxl = RbxlxParser::parse_bytes(&rbxl_bytes).unwrap();
        assert_eq!(parsed_rbxl.items.len(), 2);
        assert_eq!(parsed_rbxl.items[0].class_name, "Workspace");
        assert_eq!(parsed_rbxl.items[0].children.len(), 1);
        assert_eq!(parsed_rbxl.items[0].children[0].name(), "Baseplate");
        assert_eq!(
            parsed_rbxl.items[1].children[0].children[0]
                .properties
                .get("Size"),
            Some(&ParsedProperty::UDim2 {
                xs: 0.5,
                xo: 100,
                ys: 0.0,
                yo: 50
            })
        );
    }
}

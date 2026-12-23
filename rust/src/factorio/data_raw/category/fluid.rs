use mato_tools::serde_json::extention_map::Extention;
use serde_json::*;
use std::collections::BTreeMap;

#[derive(Default)]
pub struct Fluid {
    pub data: BTreeMap<String, Value>,
}

impl Fluid {
    pub fn init(&mut self, value: &Value) -> std::result::Result<(), String> {
        let object = value.as_object().ok_or_else(|| String::from("init fail"))?;
        self.data.append(&mut object.to_btreemap_value());
        Ok(())
    }

    pub fn get_icon_path(&self, object: &str) -> Option<String> {
        let object_data = self.data.get(object)?.as_object()?;
        let path = object_data.get("icon")?.as_str()?;
        Some(String::from(path))
    }
}

use crate::general::factorio::data_raw::category::general::{fluid, item, recipe};
use crate::general::factorio::json;
use mato_tools::serde_json::extention_map::Extention;
use serde_json::*;
use std::collections::BTreeMap;

#[derive(Default)]
pub struct DataRaw {
    pub data: BTreeMap<String, Value>,
    pub item: item::Item,
    pub recipe: recipe::Recipe,
    pub quality: bool,
    pub fluid: fluid::Fluid,
}

impl DataRaw {
    pub fn init(&mut self, path: &str) -> std::result::Result<(), String> {
        // init self data
        let mut value = json::get_value_from_path(path)?;
        let object = value
            .as_object_mut()
            .ok_or_else(|| String::from("init fail"))?;
        self.data.append(&mut object.to_btreemap_value());

        // init item
        let value_item = self.data.get("item").ok_or("data.get(item) fail")?;
        self.item.init(&value_item)?;
        // init recipe
        let value_recipe = self
            .data
            .get("recipe")
            .ok_or("data.get(recipe) fail")?
            .clone();
        self.recipe.init(value_recipe)?;
        // init fluid
        let value_fluid = self.data.get("fluid").ok_or("data.get(fluid) fail")?;
        self.fluid.init(&value_fluid)?;
        Ok(())
    }

    pub fn get_icon_path(&self, object: &str) -> Option<String> {
        // get path
        let mut path = match self.recipe.get_icon_path(object) {
            Some(p) => p,
            None => match self.item.get_icon_path(object) {
                Some(p) => p,
                None => self.fluid.get_icon_path(object)?,
            },
        };
        // fixing path
        // 1 removing garbage
        path = path.replace('_', "");
        // 2 append things
        path.insert_str(0, "data/");
        Some(path)
    }
}

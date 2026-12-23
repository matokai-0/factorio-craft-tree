use mato_tools::serde_json::extention_map::Extention;
use serde_json::*;
use std::collections::BTreeMap;

#[derive(Default)]
pub struct Recipe {
    pub data: BTreeMap<String, Value>,
    pub names: Vec<String>,
    pub ingredients: Vec<Vec<(String, i64)>>,
    pub consume: Vec<usize>,
    pub use_entity: Vec<usize>,
    pub consumed: Vec<usize>,
    pub used_entity: Vec<usize>,
}

impl Recipe {
    // init -------- -------- -------- --------
    pub fn init(&mut self, value: Value) -> std::result::Result<(), String> {
        self.init_data(value)?;
        self.names = self.data.keys().cloned().collect();
        self.init_ingredients();
        self.init_consume_use_entity();
        self.init_consumed_used_entity();
        Ok(())
    }

    fn init_data(&mut self, value: Value) -> std::result::Result<(), String> {
        let mut object = value
            .as_object()
            .ok_or_else(|| String::from("init fail"))?
            .clone();

        // filter_hidden
        object.retain(|_key, value| {
            let is_hidden = value
                .as_object()
                .and_then(|map| map.get("hidden"))
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            !is_hidden
        });

        self.data.append(&mut object.to_btreemap_value());
        Ok(())
    }

    fn init_ingredients(&mut self) {
        for name in &self.names {
            self.ingredients.push(Vec::new());
            let Some(ingredients) = self.get_ingredients_from_data(name) else {
                continue;
            };
            for (ingredient, amount) in ingredients {
                self.ingredients
                    .last_mut()
                    .unwrap()
                    .push((ingredient, amount as i64));
            }
        }
    }

    fn init_consume_use_entity(&mut self) {
        for (recipe_name, _recipe_data) in &self.data {
            self.consume.push(0);
            self.use_entity.push(0);
            let Some(ingredients) = self
                .ingredients
                .get(self.get_recipe_index(recipe_name).unwrap())
            else {
                continue;
            };
            for (_ingredient, amount) in ingredients {
                *self.consume.last_mut().unwrap() += *amount as usize;
                *self.use_entity.last_mut().unwrap() += 1;
            }
        }
    }

    // WIP
    fn init_consumed_used_entity(&mut self) {
        // resize entitys
        for _ingredients in &self.ingredients {
            self.consumed.push(0);
            self.used_entity.push(0);
        }
        // fill with data
        let mut iteration = 0;
        for ingredients in &self.ingredients {
            let _recipe_name = &self.names[iteration];
            for (ingredient_name, amount) in ingredients {
                let Some(ingredient_index) = self.names.iter().position(|s| s == ingredient_name)
                else {
                    continue;
                };
                self.consumed[ingredient_index] += *amount as usize;
                self.used_entity[ingredient_index] += 1;
            }
            iteration += 1;
        }
    }

    // getters -------- -------- -------- --------
    pub fn get_recipe_index(&self, name: &str) -> Option<usize> {
        self.names.iter().position(|s| s == name)
    }
    pub fn get_recipe_name(&self, index: usize) -> Option<&String> {
        self.names.get(index)
    }
    pub fn get_icon_path(&self, object: &str) -> Option<String> {
        let object_data = self.data.get(object)?.as_object()?;
        let path = object_data.get("icon")?.as_str()?;
        Some(String::from(path))
    }

    /// by default, Factorio keep ingredients like: type, name, amount.
    ///
    /// this function return map of: name, amount
    pub fn get_ingredients_from_data(&self, object: &str) -> Option<BTreeMap<String, usize>> {
        // getting data
        let object_data = self.data.get(object)?.as_object()?;
        let ingredients = object_data.get("ingredients")?.as_array()?;
        // fills map
        let mut map: BTreeMap<String, usize> = BTreeMap::new();
        for ingredient in ingredients {
            let ingredient = ingredient.as_object()?;
            let name = ingredient.get("name")?.as_str()?;
            let amount = ingredient.get("amount")?.as_i64()?;
            map.insert(String::from(name), amount as usize);
        }
        Some(map)
    }
}

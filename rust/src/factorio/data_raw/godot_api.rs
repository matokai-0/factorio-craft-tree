use crate::general::factorio::data_raw::data_raw::DataRaw;
use crate::general::tools::{distancev1, distancev2};
use godot::prelude::*;
use mato_tools::sorting::sorted_indexes::get_sorted_indexes;

#[derive(Default, GodotClass)]
#[class(init)]
pub struct DataRawGD {
    data: DataRaw,
}

#[godot_api]
impl DataRawGD {
    #[func]
    fn test(&mut self) -> bool {
        true
    }
    // init -------- -------- -------- --------
    #[func]
    fn init(&mut self, file_path: GString) -> i64 {
        match self.data.init(&file_path.to_string()) {
            Err(_) => return -1,
            _ => (),
        }
        0
    }

    // getters -------- -------- -------- --------
    #[func]
    fn get_recipe_names(&mut self) -> Array<GString> {
        self.data
            .recipe
            .names
            .iter()
            .map(|s| s.to_gstring())
            .collect()
    }

    #[func]
    fn get_icon_path(&mut self, name: GString) -> GString {
        if let Some(yey) = self.data.get_icon_path(&name.to_string()) {
            return yey.to_gstring();
        } else {
            return GString::from("");
        }
    }
    #[func]
    fn get_recipe_ingredients(&mut self, name: String) -> Dictionary<GString, i64> {
        let Some(map) = self
            .data
            .recipe
            .ingredients
            .get(self.data.recipe.get_recipe_index(&name).unwrap())
        else {
            return Dictionary::new();
        };
        map.iter()
            .map(|(name, amount)| (name.to_gstring(), *amount as i64))
            .collect()
    }
    #[func]
    fn get_recipe_consume(&mut self, name: String) -> i64 {
        let index = self
            .data
            .recipe
            .data
            .keys()
            .position(|k| *k == name)
            .unwrap();
        self.data.recipe.consume[index] as i64
    }
    #[func]
    fn get_recipe_use_entity(&mut self, name: String) -> i64 {
        let index = self
            .data
            .recipe
            .data
            .keys()
            .position(|k| *k == name)
            .unwrap();
        self.data.recipe.use_entity[index] as i64
    }
    #[func]
    fn get_recipe_consumed(&mut self, name: String) -> i64 {
        let Some(index) = self.data.recipe.get_recipe_index(&name) else {
            return -1;
        };
        self.data.recipe.consumed[index] as i64
    }
    #[func]
    fn get_recipe_used_entity(&mut self, name: String) -> i64 {
        let Some(index) = self.data.recipe.get_recipe_index(&name) else {
            return -1;
        };
        self.data.recipe.used_entity[index] as i64
    }

    // sorted -------- -------- -------- --------
    // return by "how many resources use this recipe"
    #[func]
    fn get_sorted_by_consume(&mut self) -> Array<i64> {
        let indexes = get_sorted_indexes(&self.data.recipe.consume);
        indexes.iter().map(|x| *x as i64).collect()
    }
    #[func]
    fn get_sorted_by_use_entity(&mut self) -> Array<i64> {
        let indexes = get_sorted_indexes(&self.data.recipe.use_entity);
        indexes.iter().map(|x| *x as i64).collect()
    }

    // return by "how many this item consumed by other recipes"
    #[func]
    fn get_sorted_by_consumed(&mut self) -> Array<i64> {
        let indexes = get_sorted_indexes(&self.data.recipe.consumed);
        indexes.iter().map(|x| *x as i64).collect()
    }
    #[func]
    fn get_sorted_by_used_entity(&mut self) -> Array<i64> {
        let indexes = get_sorted_indexes(&self.data.recipe.used_entity);
        indexes.iter().map(|x| *x as i64).collect()
    }
    // other
    #[func]
    fn get_positions_for_world2d_v1(&mut self, distance_multiply: f32) -> Array<Vector2> {
        let mut positions_gd: Array<Vector2> = array![];

        let positions_rust = match distancev1::get_positions(
            &self.data.recipe.names,
            &self.data.recipe.ingredients,
            distance_multiply as f64,
        ) {
            Ok(x) => x,
            Err(_) => return positions_gd,
        };

        for (x, y) in positions_rust {
            let vec2 = Vector2::new(x as f32, y as f32);
            positions_gd.push(vec2);
        }
        positions_gd
    }
    #[func]
    fn get_positions_for_world2d_v2(&mut self, distance_multiply: f32) -> Array<Vector2> {
        let mut positions_gd: Array<Vector2> = array![];

        let positions_rust = match distancev2::get_positions(
            &self.data.recipe.names,
            &self.data.recipe.ingredients,
            distance_multiply as f64,
        ) {
            Ok(x) => x,
            Err(_) => return positions_gd,
        };

        for (x, y) in positions_rust {
            let vec2 = Vector2::new(x as f32, y as f32);
            positions_gd.push(vec2);
        }
        positions_gd
    }

    #[func]
    fn get_recipe_index(&mut self, recipe_name: GString) -> i64 {
        //WIP
        let name_r = recipe_name.to_string();
        let names = &self.data.recipe.names;
        let index = names.iter().position(|s| *s == name_r);
        if let Some(i) = index {
            return i as i64;
        }
        return -1;
    }
}

extends Node2D

var recipes_world: Array[Node2D]
var node_recipes: Node2D
var node_lines: Node2D
var graph_type = 1
var graph_distance = 8

func init() -> int:
	node_recipes = $Recipes
	if !node_recipes:
		printerr("node_recipes assign fail")
		return -1
	node_lines = $Lines
	if !node_lines:
		printerr("node_lines assign fail")
		return -1
	if create_recipes():
		printerr("init_recipes_world fail")
		return -1
	if set_recipes():
		printerr("set_recipes fail")
		return -1
	if add_recipes_on_scene():
		printerr("add_recipes_on_scene fail")
		return -1
	reload_graph()

	return 0

func create_recipes() -> int:
	# init recipe_world_class
	var recipe_world_class = load("res://client/world2d/graph/recipe.tscn")
	if recipe_world_class == null:
		printerr("recipe_world_class load fail")
		return -1

	# generate empty recipes for world
	for _name in CommonGlobals.data_raw.get_recipe_names():
		var recipe_world = recipe_world_class.instantiate()
		if recipe_world == null:
			printerr("recipe_world_class.instantiate fail")
			return -1
		if recipe_world.init():
			printerr("recipe_world.init fail")
			return -1
		recipes_world.push_back(recipe_world)
	return 0

func set_recipes() -> int:
	var index = 0
	for name in CommonGlobals.data_raw.get_recipe_names():
		set_recipe(index, name)
		index += 1
	return 0

func set_recipe(index: int, name: String):
	var recipe_world = recipes_world[index]
	recipe_world.set_recipe_name(name)
	recipe_world.set_consume(CommonGlobals.data_raw.get_recipe_consume(name))
	recipe_world.set_use_entity(CommonGlobals.data_raw.get_recipe_use_entity(name))
	recipe_world.set_consumed(CommonGlobals.data_raw.get_recipe_consumed(name))
	recipe_world.set_used_entity(CommonGlobals.data_raw.get_recipe_used_entity(name))

	# making path to icon
	var path = CommonGlobals.data_raw.get_icon_path(name)
	if path == "": return
	var direct_path = DirAccess.open(".").get_current_dir()
	if OS.is_debug_build(): direct_path += "/../Factorio/"
	else: direct_path += "/../"
	var path_ready = direct_path + CommonGlobals.data_raw.get_icon_path(name)
	path_ready.replace("\\", "/")
	recipe_world.set_icon(path_ready)

func add_recipes_on_scene() -> int:
	for x in recipes_world:
		node_recipes.add_child(x)
	return 0

func reload_graph() -> int:
	for child in node_lines.get_children():
		node_lines.remove_child(child)
	if reposition_recipes(graph_type, graph_distance):
		printerr("reposition_recipes fail")
		return -1
	if draw_lines():
		printerr("draw_lines fail")
		return -1
	return 0


func reposition_recipes(type: int, distance_multiply: int) -> int: # dis_mul default 8
	var lenght = CommonGlobals.data_raw.get_recipe_names().size()
	var positions: Array[Vector2]
	if type == 0:
		positions = CommonGlobals.data_raw.get_positions_for_world2d_v1(distance_multiply)
	elif type == 1:
		positions = CommonGlobals.data_raw.get_positions_for_world2d_v2(distance_multiply)
	for index in lenght:
		var object = recipes_world[index]
		object.position = positions[index]
	return 0

func draw_lines() -> int:
	var index = 0
	for name_recipe in CommonGlobals.data_raw.get_recipe_names():
		var ingredients = CommonGlobals.data_raw.get_recipe_ingredients(name_recipe)
		for ingredient_name in ingredients:
			var amount: int = ingredients[ingredient_name]
			var index_ingredient = CommonGlobals.data_raw.get_recipe_index(ingredient_name)
			if index_ingredient == -1: continue
			draw_line_between_objects(recipes_world[index], recipes_world[index_ingredient], amount)
		index += 1

	return 0

func draw_line_between_objects(object1: Node2D, object2: Node2D, width: float):
	if object1.position == object2.position: return
	var line = Line2D.new()
	node_lines.add_child(line)

	line.add_point(object2.position)
	line.add_point(object1.position)

	# visual --------
	# line width
	line.width = width+2

	# texture
	line.texture_mode = Line2D.LINE_TEXTURE_TILE
	line.texture = ClientGlobals.line2d_texture

	# gradient
	line.gradient = ClientGlobals.line_gradient




func _on_b_change_graph_pressed() -> void:
	if graph_type: graph_type = 0
	else: graph_type = 1
	reload_graph()

func _on_le_graph_distance_text_submitted(new_text: String) -> void:
	graph_distance = int(new_text)
	reload_graph()

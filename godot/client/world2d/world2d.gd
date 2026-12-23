extends Node2D

var graph

func init() -> int:
	init_graph()
	init_camera()
	return 0

func init_graph() -> int:
	var graph_class = load("res://client/world2d/graph/graph.tscn")
	if graph_class == null:
		printerr("graph_class load fail")
		return -1
	graph = graph_class.instantiate()
	if graph == null:
		printerr("graph_class.instantiate fail")
		return -1
	self.add_child(graph)

	if graph.init() != 0:
		printerr("graph.init fail")
		return -1
	return 0

func init_camera() -> int:
	var camera_class = load("res://client/world2d/camera/camera.tscn")
	if camera_class == null:
		printerr("camera_class load fail")
		return -1
	var camera: Camera2D = camera_class.instantiate()
	if camera == null:
		printerr("camera_class.instantiate fail")
		return -1
	self.add_child(camera)
	camera.position = Vector2(512, 256)
	camera.zoom = Vector2(0.01, 0.01)
	return 0

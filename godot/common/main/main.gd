extends Node

var server
var client

func _ready() -> void:
	print("main: init")
	if init():
		printerr("main.init fail")
		return
	print("main: finish succefull")

func init() -> int:
	if init_server(): return -1
	if init_client(): return -1
	return 0

func init_server() -> int:
	var server_class = load("res://server/main/main_server.tscn")
	if !server_class:
		printerr("server_class load fail")
		return -1
	server = server_class.instantiate()
	if !server:
		printerr("server instantiate fail")
		return -1
	if server.init():
		printerr("server.init fail")
		return -1
	self.add_child(server)
	return 0

func init_client() -> int:
	var client_class = load("res://client/main/main_client.tscn")
	if !client_class:
		printerr("client_class load fail")
		return -1
	client = client_class.instantiate()
	if !client:
		printerr("client instantiate fail")
		return -1
	if client.init():
		printerr("client.init fail")
		return -1
	self.add_child(client)
	return 0

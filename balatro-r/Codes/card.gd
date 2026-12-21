extends Button

@export var card_texture: TextureRect
@export var shadow: Control
@export_range(0.0, 60.0, 0.5) var max_tilt_degrees: float = 20.0
@export var hover_scale: float = 1.1
@export var max_offset_shadow: float = 16.0
@export var drag_follow_speed: float = 18.0
@export var return_duration: float = 0.35

# Efecto de velocidad al arrastrar (estilo Balatro)
@export var max_velocity_tilt_deg: float = 14.0
@export var velocity_tilt_factor: float = 0.015
@export var velocity_spring_stiffness: float = 140.0
@export var velocity_damping: float = 18.0

var angle_x_max: float
var angle_y_max: float
var following_mouse: bool = false
var original_position: Vector2
var drag_offset: Vector2
var prev_position: Vector2
var tilt_angle_deg: float = 0.0
var tilt_angular_vel: float = 0.0
var tween_hover: Tween
var tween_rot: Tween
var tween_pos: Tween


func _ready() -> void:
	angle_x_max = deg_to_rad(max_tilt_degrees)
	angle_y_max = deg_to_rad(max_tilt_degrees)
	original_position = position
	prev_position = position

	if not mouse_entered.is_connected(_on_mouse_entered):
		mouse_entered.connect(_on_mouse_entered)
	if not mouse_exited.is_connected(_on_mouse_exited):
		mouse_exited.connect(_on_mouse_exited)
	if not gui_input.is_connected(_on_gui_input):
		gui_input.connect(_on_gui_input)

	if card_texture != null:
		card_texture.mouse_filter = Control.MOUSE_FILTER_IGNORE
		if card_texture.material is ShaderMaterial:
			card_texture.material = card_texture.material.duplicate()

	if shadow != null:
		shadow.mouse_filter = Control.MOUSE_FILTER_IGNORE


func _process(delta: float) -> void:
	handle_drag_and_drop(delta)
	handle_velocity_tilt(delta)
	handle_shadow(delta)


func handle_mouse_click(event: InputEvent) -> void:
	if event is InputEventMouseButton and event.button_index == MOUSE_BUTTON_LEFT:
		if event.pressed:
			start_drag()
			emit_signal("pressed")
		else:
			stop_drag()


func start_drag() -> void:
	if tween_pos and tween_pos.is_running():
		tween_pos.kill()
	original_position = position
	prev_position = position
	drag_offset = get_global_mouse_position() - global_position
	following_mouse = true


func stop_drag() -> void:
	if not following_mouse:
		return
	following_mouse = false
	if tween_pos and tween_pos.is_running():
		tween_pos.kill()
	tween_pos = create_tween().set_ease(Tween.EASE_OUT).set_trans(Tween.TRANS_BACK)
	tween_pos.tween_property(self, "position", original_position, return_duration)


func handle_drag_and_drop(delta: float) -> void:
	if following_mouse:
		var target_pos: Vector2 = get_global_mouse_position() - drag_offset
		global_position = global_position.lerp(target_pos, clamp(drag_follow_speed * delta, 0.0, 1.0))


func handle_velocity_tilt(delta: float) -> void:
	var safe_delta: float = max(delta, 0.0001)
	var velocity: Vector2 = (position - prev_position) / safe_delta
	prev_position = position

	var target_tilt: float = 0.0
	if following_mouse:
		target_tilt = clamp(velocity.x * velocity_tilt_factor, -max_velocity_tilt_deg, max_velocity_tilt_deg)

	# Oscilador amortiguado (damped spring) para movimiento fluido sin vibración
	var accel: float = (target_tilt - tilt_angle_deg) * velocity_spring_stiffness - tilt_angular_vel * velocity_damping
	tilt_angular_vel += accel * delta
	tilt_angle_deg += tilt_angular_vel * delta

	rotation_degrees = tilt_angle_deg


func handle_shadow(_delta: float) -> void:
	if shadow == null:
		return
	var center: Vector2 = get_viewport_rect().size / 2.0
	var distance: float = global_position.x - center.x
	var ratio: float = clamp(abs(distance) / max(center.x, 1.0), 0.0, 1.0)
	shadow.position.x = lerp(0.0, -sign(distance) * max_offset_shadow, ratio)


func _on_mouse_entered() -> void:
	pivot_offset = size * 0.5

	if tween_hover and tween_hover.is_running():
		tween_hover.kill()

	tween_hover = create_tween().set_ease(Tween.EASE_OUT).set_trans(Tween.TRANS_ELASTIC)
	tween_hover.tween_property(self, "scale", Vector2.ONE * hover_scale, 0.45)


func _on_gui_input(event: InputEvent) -> void:
	handle_mouse_click(event)

	if following_mouse:
		return
	if not event is InputEventMouseMotion:
		return
	if card_texture == null or card_texture.material == null:
		return

	if tween_rot and tween_rot.is_running():
		tween_rot.kill()

	var mouse_pos: Vector2 = get_local_mouse_position()
	var lerp_val_x: float = clamp(remap(mouse_pos.x, 0.0, size.x, 0.0, 1.0), 0.0, 1.0)
	var lerp_val_y: float = clamp(remap(mouse_pos.y, 0.0, size.y, 0.0, 1.0), 0.0, 1.0)

	var rot_x: float = rad_to_deg(lerp_angle(-angle_x_max, angle_x_max, lerp_val_x))
	var rot_y: float = rad_to_deg(lerp_angle(angle_y_max, -angle_y_max, lerp_val_y))

	card_texture.material.set_shader_parameter("x_rot", rot_y)
	card_texture.material.set_shader_parameter("y_rot", rot_x)


func _on_mouse_exited() -> void:
	pivot_offset = size * 0.5

	if tween_rot and tween_rot.is_running():
		tween_rot.kill()
	tween_rot = create_tween().set_ease(Tween.EASE_OUT).set_trans(Tween.TRANS_BACK).set_parallel(true)

	if card_texture != null and card_texture.material != null:
		tween_rot.tween_property(card_texture.material, "shader_parameter/x_rot", 0.0, 0.45)
		tween_rot.tween_property(card_texture.material, "shader_parameter/y_rot", 0.0, 0.45)

	if tween_hover and tween_hover.is_running():
		tween_hover.kill()
	tween_hover = create_tween().set_ease(Tween.EASE_OUT).set_trans(Tween.TRANS_ELASTIC)
	tween_hover.tween_property(self, "scale", Vector2.ONE, 0.55)

extends Control

@export var card: Control
@export var appear_duration: float = 0.85
@export var destroy_duration: float = 0.75

# 0.0 = carta completa, 1.0 = disuelta/destruida
@export var min_dissolve: float = 0.0
@export var max_dissolve: float = 1.0

# Colores según acción: blanco al aparecer, naranja al destruir
@export var appear_burn_color: Color = Color(1.0, 1.0, 1.0, 1.0)
@export var destroy_burn_color: Color = Color(1.0, 0.42, 0.05, 1.0)
@export var appear_on_ready: bool = true

# Balanceo 2D esquina a esquina (rotación desde el centro, solo en el menú)
@export var enable_menu_sway: bool = true
@export var sway_speed: float = 2.6
@export var sway_angle_deg: float = 6.0

var card_texture: TextureRect
var shader_mat: ShaderMaterial
var tween_dissolve: Tween
var time_accum: float = 0.0


func _ready() -> void:
	# Se ejecuta después del _process de la carta para evitar que otro script pise la rotación del menú
	process_priority = 100

	if card == null:
		push_warning("Menu Control: asigna la instancia de 'card' en el Inspector.")
		return

	_update_card_pivot()
	card_texture = _resolve_card_texture(card)

	if card_texture != null and card_texture.material is ShaderMaterial:
		card_texture.material = card_texture.material.duplicate()
		shader_mat = card_texture.material as ShaderMaterial

		if appear_on_ready:
			play_appear()


func _process(delta: float) -> void:
	if card == null:
		return

	_update_card_pivot()

	var is_dragging: bool = false
	if "following_mouse" in card:
		is_dragging = bool(card.get("following_mouse"))

	if enable_menu_sway and not is_dragging:
		time_accum += delta * sway_speed
		card.rotation_degrees = sin(time_accum) * sway_angle_deg


func _update_card_pivot() -> void:
	if card.size != Vector2.ZERO:
		card.pivot_offset = card.size * 0.5


func _resolve_card_texture(target_card: Node) -> TextureRect:
	if "card_texture" in target_card and target_card.get("card_texture") is TextureRect:
		return target_card.get("card_texture") as TextureRect
	return target_card.find_child("*TextureRect*", true, false) as TextureRect


func play_appear() -> void:
	if shader_mat == null:
		return

	if tween_dissolve and tween_dissolve.is_running():
		tween_dissolve.kill()

	shader_mat.set_shader_parameter("burn_color", appear_burn_color)
	shader_mat.set_shader_parameter("dissolve_value", max_dissolve)

	tween_dissolve = create_tween()
	tween_dissolve.tween_property(
		shader_mat,
		"shader_parameter/dissolve_value",
		min_dissolve,
		appear_duration
	).set_ease(Tween.EASE_OUT).set_trans(Tween.TRANS_CUBIC)


func play_destroy() -> void:
	if shader_mat == null:
		return

	if tween_dissolve and tween_dissolve.is_running():
		tween_dissolve.kill()

	shader_mat.set_shader_parameter("burn_color", destroy_burn_color)
	shader_mat.set_shader_parameter("dissolve_value", min_dissolve)

	tween_dissolve = create_tween()
	tween_dissolve.tween_property(
		shader_mat,
		"shader_parameter/dissolve_value",
		max_dissolve,
		destroy_duration
	).set_ease(Tween.EASE_IN).set_trans(Tween.TRANS_CUBIC)

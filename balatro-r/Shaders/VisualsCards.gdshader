
shader_type canvas_item;

// Camera FOV
uniform float fov : hint_range(1, 179) = 90;
uniform bool cull_back = true;
uniform float y_rot : hint_range(-180, 180) = 0.0;
uniform float x_rot : hint_range(-180, 180) = 0.0;
uniform float inset : hint_range(0, 1) = 0.0;

// Dissolve with burn edge & sparks/specks
uniform sampler2D dissolve_texture : source_color;
uniform float dissolve_value : hint_range(0, 1) = 0.0;
uniform float burn_size : hint_range(0.0, 1.0, 0.01) = 0.08;
uniform float spark_amount : hint_range(0.0, 1.0, 0.01) = 0.35;
uniform vec4 burn_color : source_color = vec4(1.0, 0.4, 0.0, 1.0);

varying flat vec2 o;
varying vec3 p;

void vertex() {
	float sin_b = sin(y_rot / 180.0 * PI);
	float cos_b = cos(y_rot / 180.0 * PI);
	float sin_c = sin(x_rot / 180.0 * PI);
	float cos_c = cos(x_rot / 180.0 * PI);

	mat3 inv_rot_mat;
	inv_rot_mat[0][0] = cos_b;
	inv_rot_mat[0][1] = 0.0;
	inv_rot_mat[0][2] = -sin_b;

	inv_rot_mat[1][0] = sin_b * sin_c;
	inv_rot_mat[1][1] = cos_c;
	inv_rot_mat[1][2] = cos_b * sin_c;

	inv_rot_mat[2][0] = sin_b * cos_c;
	inv_rot_mat[2][1] = -sin_c;
	inv_rot_mat[2][2] = cos_b * cos_c;

	float t = tan(fov / 360.0 * PI);
	p = inv_rot_mat * vec3((UV - 0.5), 0.5 / t);
	float v = (0.5 / t) + 0.5;
	p.xy *= v * inv_rot_mat[2].z;
	o = v * inv_rot_mat[2].xy;

	vec2 safe_pixel_size = max(TEXTURE_PIXEL_SIZE, vec2(0.0001));
	VERTEX += (UV - 0.5) / safe_pixel_size * t * (1.0 - inset);
}

void fragment() {
	if (cull_back && p.z <= 0.0) discard;

	float safe_z = abs(p.z) < 0.0001 ? ((p.z < 0.0) ? -0.0001 : 0.0001) : p.z;
	vec2 uv = (p.xy / safe_z).xy - o;
	vec2 card_uv = clamp(uv + 0.5, 0.0, 1.0);

	vec4 main_texture = texture(TEXTURE, card_uv);
	float n1 = texture(dissolve_texture, card_uv).r;
	// Segunda muestra desplazada del mismo ruido para brotes/chispas más irregulares
	float n2 = texture(dissolve_texture, fract(card_uv * 1.45 + vec2(0.37, 0.71))).r;
	float combined_noise = mix(n1, n2, 0.45);

	float active = step(0.001, dissolve_value) * step(dissolve_value, 0.999);
	float edge_width = max(burn_size * active, 0.0001);

	float threshold = smoothstep(combined_noise - edge_width, combined_noise, dissolve_value);
	float border = smoothstep(combined_noise, combined_noise + edge_width, dissolve_value);

	// Brotes / motas puntuales cerca del frente de disolución
	float spark_band = (1.0 - abs((1.0 - combined_noise) - dissolve_value) / max(edge_width * 1.6, 0.001));
	float sparks = smoothstep(1.0 - spark_amount * 0.5, 1.0, clamp(spark_band, 0.0, 1.0) * n2) * active;

	vec3 hot_color = clamp(burn_color.rgb * 1.5 + vec3(0.2), 0.0, 1.0);
	vec3 edge_col = mix(burn_color.rgb, hot_color, sparks);

	COLOR = main_texture;
	COLOR.rgb = mix(edge_col, main_texture.rgb, border);
	COLOR.a *= threshold * step(max(abs(uv.x), abs(uv.y)), 0.5);
}
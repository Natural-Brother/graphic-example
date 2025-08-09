#version 140

in vec2 position;
in vec2 texture_coordinates;
out vec2 v_texture_coordinates;

uniform mat4 matrix;

void main() {
    v_texture_coordinates = texture_coordinates;
    gl_Position = (matrix * vec4(position, 0.0, 1.0));
}

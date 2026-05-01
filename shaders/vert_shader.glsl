#version 140

in vec2 position;
in vec2 texture_coordinates;
out vec2 uv;

uniform mat4 matrix;
uniform mat4 matrixPos;

void main() {
    uv = texture_coordinates;
    gl_Position = (matrix * vec4(position, 0.0, 1.0)) * matrixPos;
}

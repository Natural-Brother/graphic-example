#version 140

in vec2 uv;
out vec4 color;

uniform sampler2D tex;
uniform sampler2D ntex;
uniform vec2 u_light;
uniform vec3 u_light_color;
uniform vec2 pos;

vec2 fv(vec2 a){
    return vec2(floor(a.x),floor(a.y));
}

void main() {
    vec2 position = (pos + uv);
    vec4 tnormal = texture(ntex, uv);
    vec2 normal = vec2(tnormal.x-127.5,tnormal.y-127.5);
    float brightness = dot(normalize(normal), normalize(u_light-position));
    float dist = length(u_light-position);
    color = (texture(tex, uv)  *brightness* vec4(u_light_color,1.0)) /dist;

    
}

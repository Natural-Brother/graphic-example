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
    vec3 normal = vec3(tnormal.x-0.5,tnormal.y-0.5,tnormal.z-0.5);
    vec3 light_dir = vec3(u_light,1.0)-vec3(position,0.0);
    float brightness = dot(normalize(normal), normalize(light_dir));
    float dist = length(light_dir);
    color = (texture(tex, uv)*brightness*5.0* vec4(u_light_color,1.0))/dist;

    
}

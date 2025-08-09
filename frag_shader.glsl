    #version 140
    in vec2 uv;
    in float ti;
    out vec4 color;

    void main() {   
        color = vec4(0.5 + 0.5*cos(ti+floor(uv.x*5.0 + uv.y*5.0)/3.0+vec3(0,2,4)), 1.0);
    }

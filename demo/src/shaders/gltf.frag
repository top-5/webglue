#version 300 es
precision mediump float;

in vec3 vNormal;
in vec2 vTexCoord;

layout(location = 1) uniform sampler2D uTexture;

out vec4 fragColor;

void main() {
    // Simple lighting calculation
    vec3 lightDir = normalize(vec3(1.0, 1.0, 1.0));
    vec3 normal = normalize(vNormal);
    float diff = max(dot(normal, lightDir), 0.0);
    
    // Base color (white with simple lighting)
    vec3 baseColor = vec3(0.8, 0.8, 0.8);
    vec3 ambient = vec3(0.3, 0.3, 0.3);
    vec3 color = baseColor * (ambient + diff * 0.7);
    
    fragColor = vec4(color, 1.0);
}

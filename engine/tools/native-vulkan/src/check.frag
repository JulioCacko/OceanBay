#version 450
layout(location = 0) out vec4 pixel;
void main() {
    pixel = vec4(gl_FragCoord.x < 32.0 ? 1.0 : 0.0, gl_FragCoord.y < 32.0 ? 1.0 : 0.0, 0.0, 1.0);
}

struct AspectUniform {
    aspect: vec4<f32>,
};

@group(0) @binding(0)
var<uniform> aspect_uniform: AspectUniform;

struct VertexInput {
    @location(0) position : vec3<f32>,
    @location(1) color: vec3<f32>,
}
struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) color: vec3<f32>,
}

@vertex
    fn vs_main(input :VertexInput) -> VertexOutput {
        var output: VertexOutput;

        var position = input.position;
        let aspect = aspect_uniform.aspect.x;

        if (aspect > 1.0) {
            position.x /= aspect;
        } else {
            position.y *= aspect;
        }

        output.clip_position = vec4<f32>(position, 1.0);

        output.color = input.color;

        return output;
    }

@fragment
    fn fs_main (input: VertexOutput) -> @location(0) vec4<f32> {
        return vec4<f32> (input.color, 1.0);
    }
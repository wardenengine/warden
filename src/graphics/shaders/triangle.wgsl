struct CameraUniform {
    view: mat4x4<f32>,
    projection: mat4x4<f32>,
    position: vec4<f32>,

};

@group(0) @binding(0)
var<uniform> camera: CameraUniform;


// model matrix uniform 
struct ModelUniform {
    model: mat4x4<f32> 
}

@group(1) @binding(0)
var<uniform> model_m: ModelUniform;

struct LightUniform {
    direction: vec4<f32>,
    color: vec4<f32>,
    parameters: vec4<f32>,
};

@group(2) @binding(0)
var<uniform> light: LightUniform;


struct VertexInput {
    @location(0) position : vec3<f32>,
    @location(1) color: vec3<f32>,
    @location(2) normal: vec3<f32>,
    @location(3) uv: vec2<f32>,
}
struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) color: vec3<f32>,
    @location(1) world_normal: vec3<f32>,
    @location(2) world_position: vec3<f32>,
}

@vertex
    fn vs_main(input :VertexInput) -> VertexOutput {
        var output: VertexOutput;
        let world_pos = model_m.model * vec4<f32>(input.position, 1.0);
        output.world_position = world_pos.xyz;
        output.clip_position = camera.projection * camera.view  * world_pos;
        //needs studying 


        

        output.color = input.color ;
        output.world_normal = (model_m.model * vec4<f32>(input.normal, 0.0)).xyz;
        
        return output;

    }

@fragment
    fn fs_main (input: VertexOutput) -> @location(0) vec4<f32> {
        let normal = normalize(input.world_normal);
        
        let light_dir = normalize(-light.direction.xyz);

        let diffuse = max(dot(normal, light_dir), 0.0);

        let intensity = light.parameters.x ;
        let ambient = light.parameters.y ;


        let view_direction = normalize(camera.position.xyz - input.world_position);
        // this calculates the halfway vector
        let h = normalize(light_dir + view_direction);
        // this containes the shinyness exponent 
        let p_exp = 100.0;
        // specular light 
        let spc_light =  pow(max(dot(normal, h), 0.0), p_exp);
        let specular_strength = 0.5;
        let specular = select(0.0,  specular_strength * spc_light, diffuse > 0.0);

        let light_radiance = light.color.xyz * intensity;
        let diffuse_color = diffuse * light_radiance;
        let specular_color = specular * light_radiance;

        let lighting = vec3<f32>(ambient) + diffuse_color + specular_color;

        return vec4<f32> (input.color * lighting, 1.0);
    }
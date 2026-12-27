struct Out { @builtin(position) pos: vec4f, @location(0) color: vec4f, @location(1) grad: vec3f }
@group(0) @binding(0) var ramps: texture_2d<f32>;

@vertex fn vs(@location(0) pos: vec2f, @location(1) color: vec4f, @location(2) grad: vec3f) -> Out { return Out(vec4f(pos, 0, 1), color, grad); }

@fragment fn fs(v: Out) -> @location(0) vec4f {
  let t = select(length(v.grad.xy), v.grad.x, v.grad.z > 0.0);
  let row = max(i32(round(abs(v.grad.z))) - 1, 0);
  let ramp = textureLoad(ramps, vec2i(i32(clamp(t, 0.0, 1.0) * 255.0 + 0.5), row), 0);
  return select(ramp, v.color, abs(v.grad.z) < 0.5);
}

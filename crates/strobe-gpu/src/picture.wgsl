// Draws a picture made of pixels. Its colours are already multiplied by their alpha.
struct Look { mul: vec4f, add: vec4f }
struct Out { @builtin(position) pos: vec4f, @location(0) uv: vec2f, @location(1) @interpolate(flat) at: vec3f, @location(2) @interpolate(flat) home: vec2f }
@group(0) @binding(0) var picture: texture_2d<f32>;
@group(0) @binding(1) var how: sampler;
@group(0) @binding(2) var<uniform> look: Look;

@vertex fn vs(@location(0) pos: vec2f, @location(1) color: vec4f, @location(2) grad: vec3f) -> Out { return Out(vec4f(pos, 0, 1), grad.xy, grad, color.xy); }

@fragment fn fs(v: Out) -> @location(0) vec4f {
  let smoothly = textureSample(picture, how, v.uv);
  // The tile of a map: `at` is where it lies on the map and the zoom, `home` where the map begins. The pixel of the map is
  // worked out the same way for all tiles, so between two of them none is left out.
  let part = fract(v.at.xy);
  let own = vec2i(floor((v.pos.xy - v.home) / max(v.at.z, 1e-6) - part) - floor(v.at.xy));
  let size = vec2i(textureDimensions(picture));
  let within = all(own >= vec2i(0)) && all(own < size);
  let hard = select(vec4f(0.0), textureLoad(picture, clamp(own, vec2i(0), size - 1), 0), within);
  let c = select(smoothly, hard, v.at.z > 0.0);
  if c.a <= 0.0 { return vec4f(0.0); }
  let rgb = clamp(c.rgb / c.a * look.mul.rgb + look.add.rgb, vec3f(0.0), vec3f(1.0));
  return vec4f(rgb * c.a, c.a) * look.mul.a;
}

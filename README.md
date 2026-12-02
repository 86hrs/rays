# rays

A small CPU ray tracer written in Rust, following Peter Shirley's [*Ray Tracing in One Weekend*](https://raytracing.github.io/books/RayTracingInOneWeekend.html). It renders a scene of randomly placed spheres, plus a glass cube added to the book's scene, and writes the image to standard output as a PPM file.

## Features

- **Materials:** diffuse (Lambertian), metal with adjustable fuzz, and glass (dielectric) with refraction and Schlick reflectance
- **Shapes:** spheres and axis-aligned cubes
- **Camera:** positionable, with adjustable field of view, depth of field (aperture and focus distance)
- **Anti-aliasing:** multiple random samples per pixel
- **Gamma-corrected output** in plain-text PPM (P3)
- Only one dependency: [`rand`](https://crates.io/crates/rand)

## Requirements

- [Rust](https://www.rust-lang.org/tools/install) 1.85 or newer (the crate uses the 2024 edition)
- Something that can open `.ppm` files, or a converter such as ImageMagick

## Build and render

```sh
git clone https://github.com/86hrs/rays.git
cd rays

# render to a file (always use --release, debug builds are very slow)
cargo run --release > image.ppm
```

Progress and scene information print to stderr, and the finished image goes to stdout, so redirect stdout to a file. The render is single-threaded and takes a little while.

To view the result, open `image.ppm` in an image viewer that supports PPM, or convert it:

```sh
magick image.ppm image.png      # ImageMagick 7
convert image.ppm image.png     # ImageMagick 6
```

The repo includes a sample render, `image.ppm`.

## Configuration

Render settings are constants at the top of `main()` in `src/main.rs`:

| Constant | Default | Meaning |
| --- | --- | --- |
| `ASPECT_RATIO` | `3.0 / 2.0` | Image aspect ratio |
| `IMAGE_WIDTH` | `400` | Width in pixels (height follows from the aspect ratio) |
| `SAMPLES_PER_PIXEL` | `100` | Rays per pixel, higher is less noisy but slower |
| `MAX_DEPTH` | `50` | Maximum ray bounces |

The camera position (`lookfrom`, `lookat`), `aperture` and `dist_to_focus` are set just below them, and the scene is built in `random_scene()`.

## Project layout

```
src/
  main.rs            render loop, scene setup, camera and settings
  vec3.rs            3D vector math (also used for points)
  rays.rs            ray type
  color.rs           colour output and gamma correction
  camera.rs          camera with depth of field
  hittable.rs        hit record and Hittable trait
  hittable_list.rs   collection of objects
  sphere.rs          sphere
  cube.rs            axis-aligned cube
  material.rs        Lambertian, Metal and Dielectric materials
  common.rs          constants and random helpers
image.ppm            sample render
```

## Credits

Based on [*Ray Tracing in One Weekend*](https://raytracing.github.io/books/RayTracingInOneWeekend.html) by Peter Shirley, Trevor David Black and Steve Hollasch.

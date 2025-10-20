#!/usr/bin/env python3
"""
Script to refactor all 55 LearnOpenGL examples from desktop to WASM-only init/render pattern.
Removes all #[cfg] checks, glfw::ffi calls, and splits main() into init_X_Y_Z() and render_X_Y_Z().
"""

import os
import re
from pathlib import Path

# All 55 examples that use swap_buffers
EXAMPLES = [
    # Chapter 1 - Getting Started (20 examples)
    ("_1_getting_started", "_1_1_hello_window"),
    ("_1_getting_started", "_1_2_hello_window_clear"),
    ("_1_getting_started", "_2_1_hello_triangle"),
    ("_1_getting_started", "_2_2_hello_triangle_indexed"),
    ("_1_getting_started", "_2_3_hello_triangle_exercise1"),
    ("_1_getting_started", "_2_4_hello_triangle_exercise2"),
    ("_1_getting_started", "_2_5_hello_triangle_exercise3"),
    ("_1_getting_started", "_3_1_shaders_uniform"),
    ("_1_getting_started", "_3_2_shaders_interpolation"),
    ("_1_getting_started", "_3_3_shaders_class"),
    ("_1_getting_started", "_4_1_textures"),
    ("_1_getting_started", "_4_2_textures_combined"),
    ("_1_getting_started", "_5_1_transformations"),
    ("_1_getting_started", "_6_1_coordinate_systems"),
    ("_1_getting_started", "_6_2_coordinate_systems_depth"),
    ("_1_getting_started", "_6_3_coordinate_systems_multiple"),
    ("_1_getting_started", "_7_1_camera_circle"),
    ("_1_getting_started", "_7_2_camera_keyboard_dt"),
    ("_1_getting_started", "_7_3_camera_mouse_zoom"),
    ("_1_getting_started", "_7_4_camera_class"),
    # Chapter 2 - Lighting (9 examples)
    ("_2_lighting", "_1_colors"),
    ("_2_lighting", "_2_1_basic_lighting_diffuse"),
    ("_2_lighting", "_2_2_basic_lighting_specular"),
    ("_2_lighting", "_3_1_materials"),
    ("_2_lighting", "_4_1_lighting_maps_diffuse_map"),
    ("_2_lighting", "_4_2_lighting_maps_specular_map"),
    ("_2_lighting", "_5_1_light_casters_directional"),
    ("_2_lighting", "_5_2_light_casters_point"),
    ("_2_lighting", "_5_3_light_casters_spot"),
    ("_2_lighting", "_5_4_light_casters_spot_soft"),
    ("_2_lighting", "_6_multiple_lights"),
    # Chapter 3 - Model Loading (1 example)
    ("_3_model_loading", "_1_model_loading"),
    # Chapter 4 - Advanced OpenGL (14 examples)
    ("_4_advanced_opengl", "_1_1_depth_testing"),
    ("_4_advanced_opengl", "_1_2_depth_testing_view"),
    ("_4_advanced_opengl", "_2_stencil_testing"),
    ("_4_advanced_opengl", "_3_1_blending_discard"),
    ("_4_advanced_opengl", "_3_2_blending_sorted"),
    ("_4_advanced_opengl", "_5_1_framebuffers"),
    ("_4_advanced_opengl", "_6_1_cubemaps_skybox"),
    ("_4_advanced_opengl", "_6_2_cubemaps_environment_mapping"),
    ("_4_advanced_opengl", "_8_advanced_glsl_ubo"),
    ("_4_advanced_opengl", "_9_1_geometry_shader_houses"),
    ("_4_advanced_opengl", "_9_2_geometry_shader_exploding"),
    ("_4_advanced_opengl", "_9_3_normal_visualization"),
    ("_4_advanced_opengl", "_10_1_instancing_quads"),
    ("_4_advanced_opengl", "_10_2_asteroids"),
    ("_4_advanced_opengl", "_10_3_asteroids_instanced"),
    ("_4_advanced_opengl", "_11_anti_aliasing_offscreen"),
    # Chapter 5 - Advanced Lighting (4 examples)
    ("_5_advanced_lighting", "_1_advanced_lighting"),
    ("_5_advanced_lighting", "_2_gamma_correction"),
    ("_5_advanced_lighting", "_4_normal_mapping"),
    ("_5_advanced_lighting", "_6_hdr"),
    # Chapter 6 - PBR (2 examples)
    ("_6_pbr", "_1_1_lighting"),
    ("_6_pbr", "_1_2_lighting_textured"),
    # Chapter 7 - In Practice (1 example)
    ("_7_in_practice", "_1_debugging"),
]

def get_example_number(chapter, example):
    """Extract numeric IDs from example names like '1_7_1' from '_7_1_camera_circle'"""
    chapter_num = chapter.split("_")[0].lstrip("_")
    parts = example.split("_")
    # Examples like _7_1_camera_circle -> 1_7_1
    # Examples like _2_2_hello_triangle_indexed -> 1_2_2
    if len(parts) >= 3:
        return f"{chapter_num}_{parts[0].lstrip('_')}_{parts[1]}"
    return f"{chapter_num}_{parts[0].lstrip('_')}"

def main():
    base_path = Path("c:/build/webglue/external/learn-opengl-rs/src")
    
    for chapter, example in EXAMPLES:
        file_path = base_path / chapter / f"{example}.rs"
        if not file_path.exists():
            print(f"❌ Not found: {file_path}")
            continue
            
        example_id = get_example_number(chapter, example)
        print(f"✅ Processing {chapter}/{example} -> {example_id}")

if __name__ == "__main__":
    main()

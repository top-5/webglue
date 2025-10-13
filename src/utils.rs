//! Utility functions for webglue
//! 
//! Provides helpers for common WebGL operations, especially for WASM/browser environments.

#![allow(dead_code)]

/// Load binary data from a URL (async, WASM only)
/// 
/// This is useful for loading GLTF files, textures, and other assets from URLs
/// in browser environments.
/// 
/// # Example
/// ```no_run
/// use webglue::utils;
/// 
/// async fn load_model() {
///     let gltf_data = utils::load_binary_from_url("/models/Box.gltf").await.unwrap();
///     // Process GLTF data...
/// }
/// ```
#[cfg(target_arch = "wasm32")]
pub async fn load_binary_from_url(url: &str) -> Result<Vec<u8>, String> {
    use wasm_bindgen::JsCast;
    use wasm_bindgen_futures::JsFuture;
    use web_sys::{Request, RequestInit, RequestMode, Response};

    let opts = RequestInit::new();
    opts.set_method("GET");
    opts.set_mode(RequestMode::Cors);

    let request = Request::new_with_str_and_init(url, &opts)
        .map_err(|e| format!("Failed to create request: {:?}", e))?;

    let window = web_sys::window().ok_or("No window object")?;
    let resp_value = JsFuture::from(window.fetch_with_request(&request))
        .await
        .map_err(|e| format!("Fetch failed: {:?}", e))?;

    let resp: Response = resp_value
        .dyn_into()
        .map_err(|_| "Failed to cast to Response")?;

    if !resp.ok() {
        return Err(format!("HTTP error: {}", resp.status()));
    }

    let array_buffer = JsFuture::from(
        resp.array_buffer()
            .map_err(|e| format!("Failed to get array buffer: {:?}", e))?,
    )
    .await
    .map_err(|e| format!("Failed to read array buffer: {:?}", e))?;

    let uint8_array = js_sys::Uint8Array::new(&array_buffer);
    let mut data = vec![0u8; uint8_array.length() as usize];
    uint8_array.copy_to(&mut data);

    Ok(data)
}

/// Load text data from a URL (async, WASM only)
/// 
/// Useful for loading JSON, shader source, or other text-based assets.
/// 
/// # Example
/// ```no_run
/// use webglue::utils;
/// 
/// async fn load_shader() {
///     let shader_src = utils::load_text_from_url("/shaders/vertex.glsl").await.unwrap();
///     // Compile shader...
/// }
/// ```
#[cfg(target_arch = "wasm32")]
pub async fn load_text_from_url(url: &str) -> Result<String, String> {
    use wasm_bindgen::JsCast;
    use wasm_bindgen_futures::JsFuture;
    use web_sys::{Request, RequestInit, RequestMode, Response};

    let opts = RequestInit::new();
    opts.set_method("GET");
    opts.set_mode(RequestMode::Cors);

    let request = Request::new_with_str_and_init(url, &opts)
        .map_err(|e| format!("Failed to create request: {:?}", e))?;

    let window = web_sys::window().ok_or("No window object")?;
    let resp_value = JsFuture::from(window.fetch_with_request(&request))
        .await
        .map_err(|e| format!("Fetch failed: {:?}", e))?;

    let resp: Response = resp_value
        .dyn_into()
        .map_err(|_| "Failed to cast to Response")?;

    if !resp.ok() {
        return Err(format!("HTTP error: {}", resp.status()));
    }

    let text = JsFuture::from(
        resp.text()
            .map_err(|e| format!("Failed to get text: {:?}", e))?,
    )
    .await
    .map_err(|e| format!("Failed to read text: {:?}", e))?;

    text.as_string()
        .ok_or_else(|| "Failed to convert to string".to_string())
}

/// Load an image from a URL (async, WASM only)
/// 
/// Returns (width, height, RGBA pixel data).
/// The image is automatically converted to RGBA format.
/// 
/// # Example
/// ```no_run
/// use webglue::utils;
/// 
/// async fn load_texture() {
///     let (width, height, pixels) = utils::load_image_from_url("/textures/earth.jpg").await.unwrap();
///     // Upload to GL texture...
/// }
/// ```
#[cfg(target_arch = "wasm32")]
pub async fn load_image_from_url(url: &str) -> Result<(u32, u32, Vec<u8>), String> {
    use wasm_bindgen::prelude::*;
    use wasm_bindgen::JsCast;
    use wasm_bindgen_futures::JsFuture;
    use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement, HtmlImageElement};

    // Create image element
    let img = HtmlImageElement::new().map_err(|e| format!("Failed to create image: {:?}", e))?;
    
    // Set up promise for image load
    let promise = js_sys::Promise::new(&mut |resolve, reject| {
        let _img_clone = img.clone();
        let onload = Closure::once(Box::new(move || {
            resolve.call0(&JsValue::NULL).unwrap();
        }) as Box<dyn FnOnce()>);
        
        let onerror = Closure::once(Box::new(move |e: web_sys::Event| {
            reject.call1(&JsValue::NULL, &e).unwrap();
        }) as Box<dyn FnOnce(_)>);
        
        img.set_onload(Some(onload.as_ref().unchecked_ref()));
        img.set_onerror(Some(onerror.as_ref().unchecked_ref()));
        
        onload.forget();
        onerror.forget();
    });

    // Start loading
    img.set_cross_origin(Some("anonymous"));
    img.set_src(url);

    // Wait for load
    JsFuture::from(promise)
        .await
        .map_err(|e| format!("Image load failed: {:?}", e))?;

    // Get image dimensions
    let width = img.width();
    let height = img.height();

    // Create canvas to extract pixel data
    let document = web_sys::window()
        .ok_or("No window")?
        .document()
        .ok_or("No document")?;
    
    let canvas = document
        .create_element("canvas")
        .map_err(|e| format!("Failed to create canvas: {:?}", e))?
        .dyn_into::<HtmlCanvasElement>()
        .map_err(|_| "Failed to cast to canvas")?;
    
    canvas.set_width(width);
    canvas.set_height(height);

    let context = canvas
        .get_context("2d")
        .map_err(|e| format!("Failed to get 2d context: {:?}", e))?
        .ok_or("No 2d context")?
        .dyn_into::<CanvasRenderingContext2d>()
        .map_err(|_| "Failed to cast to 2d context")?;

    // Draw image to canvas
    context
        .draw_image_with_html_image_element(&img, 0.0, 0.0)
        .map_err(|e| format!("Failed to draw image: {:?}", e))?;

    // Get pixel data
    let image_data = context
        .get_image_data(0.0, 0.0, width as f64, height as f64)
        .map_err(|e| format!("Failed to get image data: {:?}", e))?;

    let pixels = image_data.data().0;

    Ok((width, height, pixels))
}

// Stub versions for non-WASM platforms
#[cfg(not(target_arch = "wasm32"))]
pub async fn load_binary_from_url(_url: &str) -> Result<Vec<u8>, String> {
    Err("URL loading only supported on WASM target".to_string())
}

#[cfg(not(target_arch = "wasm32"))]
pub async fn load_text_from_url(_url: &str) -> Result<String, String> {
    Err("URL loading only supported on WASM target".to_string())
}

#[cfg(not(target_arch = "wasm32"))]
pub async fn load_image_from_url(_url: &str) -> Result<(u32, u32, Vec<u8>), String> {
    Err("URL loading only supported on WASM target".to_string())
}

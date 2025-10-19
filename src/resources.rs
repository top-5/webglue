// Resource loading for WASM environments
// Provides polyfills for std::fs operations using synchronous XHR

#[cfg(not(target_arch = "wasm32"))]
use std::fs;
#[cfg(not(target_arch = "wasm32"))]
use std::io::Read;

/// Load a text file synchronously
/// On desktop, uses std::fs. On WASM, uses synchronous XHR.
pub fn load_string_sync(path: &str) -> Result<String, String> {
    #[cfg(not(target_arch = "wasm32"))]
    {
        let mut file = fs::File::open(path)
            .map_err(|e| format!("Failed to open {}: {}", path, e))?;
        let mut contents = String::new();
        file.read_to_string(&mut contents)
            .map_err(|e| format!("Failed to read {}: {}", path, e))?;
        Ok(contents)
    }
    
    #[cfg(target_arch = "wasm32")]
    {
        use web_sys::XmlHttpRequest;
        
        let xhr = XmlHttpRequest::new()
            .map_err(|_| "Failed to create XHR".to_string())?;
        
        // Synchronous request (third parameter = false)
        xhr.open_with_async("GET", path, false)
            .map_err(|_| format!("Failed to open XHR for {}", path))?;
        
        xhr.send()
            .map_err(|_| format!("Failed to send XHR for {}", path))?;
        
        if xhr.status().unwrap_or(0) != 200 {
            return Err(format!("HTTP {} loading {}", xhr.status().unwrap_or(0), path));
        }
        
        let text = xhr.response_text()
            .map_err(|_| format!("Failed to get response text for {}", path))?
            .ok_or_else(|| format!("No response text for {}", path))?;
        
        web_sys::console::log_1(&format!("✅ Loaded resource: {} ({} bytes)", path, text.len()).into());
        Ok(text)
    }
}

/// Load binary data synchronously using XHR responseText with Latin1 encoding
pub fn load_bytes_sync(path: &str) -> Result<Vec<u8>, String> {
    #[cfg(not(target_arch = "wasm32"))]
    {
        let mut file = fs::File::open(path)
            .map_err(|e| format!("Failed to open {}: {}", path, e))?;
        let mut contents = Vec::new();
        file.read_to_end(&mut contents)
            .map_err(|e| format!("Failed to read {}: {}", path, e))?;
        Ok(contents)
    }
    
    #[cfg(target_arch = "wasm32")]
    {
        use web_sys::XmlHttpRequest;
        
        let xhr = XmlHttpRequest::new()
            .map_err(|_| "Failed to create XHR".to_string())?;
        
        xhr.open_with_async("GET", path, false)
            .map_err(|_| format!("Failed to open XHR for {}", path))?;
        
        // Override MIME type to force binary mode
        // This makes each byte appear as a character code 0-255
        xhr.override_mime_type("text/plain; charset=x-user-defined")
            .map_err(|_| format!("Failed to set MIME type for {}", path))?;
        
        xhr.send()
            .map_err(|_| format!("Failed to send XHR for {}", path))?;
        
        if xhr.status().unwrap_or(0) != 200 {
            return Err(format!("HTTP {} loading {}", xhr.status().unwrap_or(0), path));
        }
        
        // Get response as text
        let response_text = xhr.response_text()
            .map_err(|_| format!("Failed to get response for {}", path))?
            .ok_or_else(|| format!("No response for {}", path))?;
        
        // Convert JavaScript string to bytes using correct charset interpretation
        // Each "character" in the x-user-defined charset represents a byte value
        let bytes: Vec<u8> = response_text
            .encode_utf16()
            .map(|c| (c & 0xFF) as u8)
            .collect();
        
        web_sys::console::log_1(&format!("✅ Loaded binary resource: {} ({} bytes)", path, bytes.len()).into());
        Ok(bytes)
    }
}

/// Load an image from a path (returns RGBA8 data)
pub fn load_image(path: &str) -> Result<(Vec<u8>, u32, u32), String> {
    let bytes = load_bytes_sync(path)?;
    
    // Use the image crate to decode
    let img = image::load_from_memory(&bytes)
        .map_err(|e| format!("Failed to decode image {}: {}", path, e))?;
    
    let rgba = img.to_rgba8();
    let (width, height) = rgba.dimensions();
    
    Ok((rgba.into_raw(), width, height))
}

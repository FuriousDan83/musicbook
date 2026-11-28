use wasm_bindgen::prelude::*;

use crate::chart::build_chart;
use crate::song::Song;

#[wasm_bindgen]
pub fn build_chart_json(song_json: &str, target_key: &str) -> Result<String, JsValue> {
    let song = serde_json::from_str(song_json)
        .map_err(|error| JsValue::from_str(&format!("Invalid song JSON: {error}")))?;

    let sections = build_chart(&song, target_key) 
        .map_err(|error| JsValue::from_str(&error))?;

    serde_json::to_string(&sections)
        .map_err(|error| JsValue::from_str(&format!("Could not encode chart: {error}")))
}

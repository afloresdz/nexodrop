//! Dos «móviles» de mentira hablando solo con órdenes en JSON, como hace la app.

use std::{sync::Mutex, time::Instant};

use super::*;

#[derive(Default)]
struct Fake {
    events: Mutex<Vec<Value>>,
    text: Mutex<String>,
}

impl Phone for Fake {
    fn changed(&self) {}
    fn event(&self, event: Value) {
        self.events.lock().unwrap().push(event);
    }
    fn battery(&self) -> Option<(u8, bool)> {
        Some((64, true))
    }
    fn write_text(&self, text: &str) -> io::Result<()> {
        *self.text.lock().unwrap() = text.into();
        Ok(())
    }
    fn write_image(&self, _: &[u8]) -> io::Result<()> {
        Ok(())
    }
    fn open(&self, uri: &str) -> io::Result<File> {
        File::open(uri)
    }
    fn headsets(&self) -> io::Result<Vec<Headset>> {
        Ok(serde_json::from_str(r#"[{"address":"ac800a112233","name":"WH-1000XM5","connected":true}]"#)?)
    }
    fn connect(&self, _: &str) -> io::Result<()> {
        Ok(())
    }
    fn disconnect(&self, _: &str) -> io::Result<()> {
        Ok(())
    }
    fn playing(&self) -> bool {
        false
    }
    fn in_call(&self) -> bool {
        false
    }
}

fn phone(name: &str, model: &str) -> (Engine, Arc<Fake>, tempfile::TempDir) {
    let (dir, fake) = (tempfile::tempdir().unwrap(), Arc::new(Fake::default()));
    let config = json!({
        "dataDir": dir.path().join("datos"), "downloads": dir.path().join("NexoDrop"),
        "name": name, "model": model, "tablet": false, "discovery": false,
    });
    std::fs::create_dir_all(dir.path().join("NexoDrop")).unwrap();
    (Engine::start(serde_json::from_value(config).unwrap(), fake.clone()).unwrap(), fake, dir)
}

fn state(e: &Engine) -> Value {
    serde_json::from_str(&e.snapshot()).unwrap()
}

fn until(what: &str, mut ok: impl FnMut() -> bool) {
    let start = Instant::now();
    while !ok() {
        assert!(start.elapsed() < Duration::from_secs(15), "no ocurrió: {what}");
        std::thread::sleep(Duration::from_millis(20));
    }
}

#[test]
fn a_phone_does_everything_with_json_orders() {
    let (a, _, dir) = phone("Pixel de Ana", "Google Pixel 9");
    let (b, there, _keep) = phone("Galaxy de Luis", "samsung SM-S938B");
    let order = |e: &Engine, v: Value| e.call(&v.to_string());
    assert_eq!(state(&a)["me"]["form"], "phone");

    for e in [&a, &b] {
        order(e, json!({ "do": "setVisibility", "visibility": "everyone" })).unwrap();
    }
    let address = format!("127.0.0.1:{}", state(&b)["me"]["port"]);
    std::thread::scope(|s| {
        let pairing = s.spawn(|| order(&a, json!({ "do": "pairAddress", "address": address })));
        until("los dos ven el código", || [&a, &b].iter().all(|e| state(e)["prompts"].as_array().unwrap().len() == 1));
        assert_eq!(state(&a)["prompts"][0]["kind"]["code"], state(&b)["prompts"][0]["kind"]["code"]);
        for e in [&a, &b] {
            order(e, json!({ "do": "answer", "prompt": state(e)["prompts"][0]["id"], "accept": true, "mine": true })).unwrap();
        }
        pairing.join().unwrap().unwrap();
    });
    assert_eq!((&state(&a)["me"]["family"], &state(&a)["devices"][0]["family"]), (&json!(true), &json!(true)));
    until("batería y cascos", || {
        let d = &state(&a)["devices"][0];
        d["battery"] == 64 && d["charging"] == true && state(&a)["headsets"][0]["known"].as_array().unwrap().len() == 2
    });
    assert_eq!(state(&a)["headsets"][0]["address"], "AC:80:0A:11:22:33");

    let to = state(&a)["devices"][0]["id"].clone();
    assert_eq!(order(&a, json!({ "do": "shareText", "text": "hola", "to": null })).unwrap(), 1);
    until("llega el texto", || *there.text.lock().unwrap() == "hola");

    let photo = dir.path().join("prestada");
    std::fs::write(&photo, vec![7; 1_500_000]).unwrap();
    let file = json!({ "uri": photo, "name": "Viaje/mar.jpg", "size": 1_500_000 });
    order(&a, json!({ "do": "send", "device": to, "files": [file] })).unwrap();
    until("avisa del archivo", || there.events.lock().unwrap().iter().any(|e| e["type"] == "files"));

    order(&a, json!({ "do": "openUrl", "device": to, "url": "https://ejemplo.es" })).unwrap();
    until("avisa del enlace", || there.events.lock().unwrap().iter().any(|e| e["url"] == "https://ejemplo.es"));
    assert!(order(&a, json!({ "do": "openUrl", "device": to, "url": "file:///etc/passwd" })).is_err());
    assert!(a.call(r#"{"do":"inventada"}"#).is_err());

    // Las actualizaciones las lleva la app; el motor comprueba y lo enseña.
    assert_eq!(state(&a)["me"]["update"], Value::Null);
    order(&a, json!({"do": "setUpdate", "stage": "manual", "version": "9.9.9"})).unwrap();
    order(&a, json!({"do": "setAutoUpdate", "on": false})).unwrap();
    assert_eq!(state(&a)["me"]["update"], json!({"auto": false, "stage": "manual", "version": "9.9.9"}));
    assert!(order(&a, json!({"do": "newer", "list": "00\n{\"app\":\"NexoDrop\",\"version\":\"9.9.9\",\"files\":{}}"})).is_err());
    assert!(a.share_image(b"no es un png".to_vec(), None).is_err());
    a.stop();
    b.stop();
}

#[test]
fn image_size_comes_from_the_header() {
    let mut png = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR".to_vec();
    png.extend([0, 0, 2, 128, 0, 0, 1, 224]);
    assert_eq!(png_size(&png), Some((640, 480)));
    assert_eq!(png_size(&png[..20]), None);
    assert_eq!(png_size(&[0; 40]), None);
}

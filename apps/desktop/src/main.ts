import { mount } from "svelte";
import App from "./App.svelte";
import Share from "./Share.svelte";
import "./app.css";

// La ventana que sale al compartir desde otra app.
mount(location.hash.startsWith("#compartir") ? Share : App, { target: document.getElementById("app")! });

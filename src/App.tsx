import { useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { convertFileSrc } from "@tauri-apps/api/core";

import "./App.css";

function App() {

  const [image, setImage] = useState<string| null>(null)

  async function capture() {
    const path = await invoke<string>("capture_screen")
    console.log(image);
    setImage(path);
  }

  return (
    <main className="container">
   <button onClick={capture}>Capturar pantalla</button>

    {image && (
      <img
        src={convertFileSrc(image)}
        style={{ width: 300, marginTop: 20 }}
      />
    )}
    </main>
  );
}

export default App;

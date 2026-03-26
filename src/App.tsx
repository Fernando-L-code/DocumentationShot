import { useState } from "react";
import { convertFileSrc, invoke } from "@tauri-apps/api/core";

type Capture = {
  id: string;
  path: string;
  note: string;
};

function App() {
  const [captures, setCaptures] = useState<Capture[]>([]);

  async function handleCapture() {
    console.log("invoke:", invoke);
    const path = await invoke<any>("capture_screen");
    setCaptures((prev) => [
      ...prev,
      {
        id: crypto.randomUUID(),
        path,
        note: "",
      },
    ]);

    console.log(captures)
  }

  function updateNote(id: string, value: string) {
    setCaptures((prev) =>
      prev.map((c) =>
        c.id === id ? { ...c, note: value } : c
      )
    );
  }

  return (
    <div style={{ padding: 20, maxWidth: 600, margin: "0 auto" }}>
      <h1>Documentation Shot</h1>

      <button onClick={handleCapture}>
        Capturar pantalla
      </button>

      <div style={{ marginTop: 20 }}>
        {captures.map((c, index) => (
          <div
            key={c.id}
            style={{
              marginBottom: 20,
              border: "1px solid #ccc",
              borderRadius: 8,
              padding: 12,
              background: "#f9f9f9",
            }}
          >
            <strong>Paso {index + 1}</strong>
            <img
              src={convertFileSrc(c.path)}
                onError={(e) => console.error("Error cargando imagen", e)}
              style={{
                width: "100%",
                marginTop: 10,
                borderRadius: 6,
              }}
            />

            <textarea
              placeholder="Escribe una nota..."
              value={c.note}
              onChange={(e) =>
                updateNote(c.id, e.target.value)
              }
              style={{
                width: "100%",
                marginTop: 10,
                height: 80,
                resize: "none",
              }}
            />
          </div>
        ))}
      </div>
    </div>
  );
}

export default App;
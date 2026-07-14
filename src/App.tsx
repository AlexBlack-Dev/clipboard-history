import { useEffect, useState, useCallback } from "react";
import { invoke } from "@tauri-apps/api/core";

interface ClipEntry {
  content: string;
  timestamp: string;
}

const formatter = new Intl.DateTimeFormat("en-US", {
  month: "short",
  day: "numeric",
  hour: "2-digit",
  minute: "2-digit",
});

export default function App() {
  const [entries, setEntries] = useState<ClipEntry[]>([]);
  const [filter, setFilter] = useState("");
  const [pinned, setPinned] = useState(false);
  const [alwaysOnTop, setAlwaysOnTop] = useState(false);

  const fetchHistory = useCallback(async () => {
    const h = await invoke<ClipEntry[]>("get_history");
    setEntries(h);
  }, []);

  useEffect(() => {
    fetchHistory();
    const id = setInterval(fetchHistory, 2000);
    return () => clearInterval(id);
  }, [fetchHistory]);

  const filtered = filter
    ? entries.filter((e) =>
        e.content.toLowerCase().includes(filter.toLowerCase()),
      )
    : entries;

  return (
    <div className="app" data-pinned={pinned}>
      <header>
        <h1>Clipboard History</h1>
        <div className="badge">{entries.length}</div>
      </header>

      <div className="toolbar">
        <input
          autoFocus
          placeholder="Search..."
          value={filter}
          onChange={(e) => setFilter(e.target.value)}
        />
        <button
          className="icon-btn"
          data-active={pinned}
          onClick={() => setPinned((p) => !p)}
          title="Pin window"
        >
          📌
        </button>
        <button
          className="icon-btn"
          onClick={async () => {
            await invoke("clear_history");
            setEntries([]);
          }}
          title="Clear history"
        >
          🗑
        </button>
      </div>

      <ul className="entries">
        {filtered.map((e, i) => (
          <li
            key={`${e.timestamp}-${i}`}
            onClick={async () => {
              try {
                await navigator.clipboard.writeText(e.content);
              } catch {
                const { writeText } = await import(
                  "@tauri-apps/plugin-clipboard-manager"
                );
                await writeText(e.content);
              }
            }}
          >
            <div className="entry-content">{e.content}</div>
            <div className="entry-time">
              {formatter.format(new Date(e.timestamp))}
            </div>
          </li>
        ))}
      </ul>

      {filtered.length === 0 && (
        <div className="empty">
          {filter ? "No matches" : "Clipboard is empty"}
        </div>
      )}
    </div>
  );
}

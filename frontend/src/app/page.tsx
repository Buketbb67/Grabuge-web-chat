"use client";

import { useEffect, useState } from "react";
import { connectSocket } from "../lib/socket";

export default function Home() {
  const [messages, setMessages] = useState<string[]>([]);
  const [input, setInput] = useState("");

  useEffect(() => {
    const socket = connectSocket();

    // Se connecter au serveur WS
    socket.connect();

    // Quand on reçoit un message
    socket.on("new_message", (msg: { content: string; user_id: number }) => {
      setMessages((prev) => [...prev, `User ${msg.user_id}: ${msg.content}`]);
    });

    // Nettoyage
    return () => {
      socket.disconnect();
    };
  }, []);

  const joinChannel = () => {
    const socket = connectSocket();
    socket.emit("join_channel", { channel_id: 1 });
  };

  const sendMessage = () => {
    const socket = connectSocket();
    socket.emit("send_message", { channel_id: 1, content: input });
    setInput("");
  };

  return (
    <div className="flex flex-col items-center justify-center min-h-screen gap-4 bg-zinc-50 dark:bg-black p-8">
      <h1 className="text-2xl font-bold text-black dark:text-zinc-50">
        WebSocket Test
      </h1>

      <button
        className="px-4 py-2 bg-blue-600 text-white rounded"
        onClick={joinChannel}
      >
        Join Channel 1
      </button>

      <div className="flex gap-2">
        <input
          className="border p-2 rounded"
          value={input}
          onChange={(e) => setInput(e.target.value)}
        />
        <button
          className="px-4 py-2 bg-green-600 text-white rounded"
          onClick={sendMessage}
        >
          Send
        </button>
      </div>

      <div className="mt-4 w-full max-w-md border-t pt-2">
        {messages.map((msg, i) => (
          <div key={i} className="text-black dark:text-zinc-50">
            {msg}
          </div>
        ))}
      </div>
    </div>
  );
}

import { io, Socket } from "socket.io-client";

let socket: Socket | null = null;

export const connectSocket = () => {
  if (!socket) {
    // URL du backend 
    socket = io("http://localhost:3000", {
      autoConnect: false,
    });
  }
  return socket;
};

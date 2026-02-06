import { io, Socket } from "socket.io-client";
import {API_URL} from '../config';

let socket: Socket | null = null;

export const connectSocket = () => {
  if (!socket) {
    // URL du backend 
    socket = io(API_URL, {
      autoConnect: false,
    });
  }
  return socket;
};

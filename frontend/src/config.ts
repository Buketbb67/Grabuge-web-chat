// Fichier: src/config.ts

const LAN_IP = "localhost";
const BACKEND_PORT = "3000";

export const API_URL = process.env.NEXT_PUBLIC_API_URL || `http://${LAN_IP}:${BACKEND_PORT}`;
export const SOCKET_URL = process.env.NEXT_PUBLIC_SOCKET_URL || `ws://${LAN_IP}:${BACKEND_PORT}`;
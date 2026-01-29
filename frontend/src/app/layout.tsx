import type { Metadata } from "next";
import { Space_Mono, Archivo_Black } from "next/font/google";
import "./globals.css";

const spaceMono = Space_Mono({
  weight: ['400', '700'],
  subsets: ["latin"],
  variable: "--font-space",
});

const archivo = Archivo_Black({
  weight: "400",
  subsets: ["latin"],
  variable: "--font-archivo",
});

export const metadata: Metadata = {
  title: "GRABUGE",
  description: "Real Time Chat Application",
};

export default function RootLayout({
  children,
}: Readonly<{
  children: React.ReactNode;
}>) {
  return (
    <html lang="fr">
      {/* 3. Injection des variables CSS de polices dans le body */}
      <body className={`${spaceMono.variable} ${archivo.variable} bg-grabuge-black text-grabuge-white antialiased`}>
        {children}
      </body>
    </html>
  );
}
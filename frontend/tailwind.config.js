/** @type {import('tailwindcss').Config} */
module.exports = {
  content: [
    "./src/pages/**/*.{js,ts,jsx,tsx,mdx}",
    "./src/components/**/*.{js,ts,jsx,tsx,mdx}",
    "./src/app/**/*.{js,ts,jsx,tsx,mdx}",
  ],
  theme: {
    extend: {
      colors: {
        grabuge: {
          black: "#050505",   
          surface: "#1a1a1a", 
          white: "#F0F0F0",   
          acid: "#E6FF00",
          danger: "#FF2A2A",  
        },
      },
      fontFamily: {
        mono: ["var(--font-space)", "monospace"],
        display: ["var(--font-archivo)", "sans-serif"],
      },
      boxShadow: {
        'hard': '4px 4px 0px 0px #F0F0F0',
        'hard-acid': '4px 4px 0px 0px #E6FF00',
        'hard-reverse': '-4px 4px 0px 0px #F0F0F0',
      },
      borderWidth: {
        '3': '3px',
      }
    },
  },
  plugins: [],
};
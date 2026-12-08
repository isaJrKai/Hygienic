export default {
  content: [
    "../crates/hygienic-web/templates/**/*.html",
    "../crates/hygienic-web/src/**/*.rs",
    "./src/enhance.js"
  ],
  theme: {
    extend: {
      colors: {
        brand: { 50: "#F4F7FD", 100: "#E4ECFB", 600: "#1B56C4", 700: "#13439B", 900: "#0B2A5B" },
        ink: { 300: "#D0D5DD", 600: "#475467", 900: "#101828" },
        success: { 50: "#ECFDF3", 700: "#05603A" },
        warning: { 50: "#FFFAEB", 700: "#B54708" },
        danger: { 50: "#FEF3F2", 700: "#B42318" }
      },
      maxWidth: { content: "1200px" }
    }
  },
  plugins: []
};

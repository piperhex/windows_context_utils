import "antd/dist/reset.css";
import { createRoot } from "react-dom/client";
import { Root } from "./Root";
import "./styles.css";

const appRoot = document.querySelector<HTMLDivElement>("#app");

if (!appRoot) {
  throw new Error("App root not found");
}

createRoot(appRoot).render(<Root />);

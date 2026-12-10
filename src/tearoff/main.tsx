import { createRoot } from "react-dom/client";
import { WidgetFrame } from "../shared/WidgetFrame";
import "../shared/styles.css";

createRoot(document.getElementById("root")!).render(<WidgetFrame title="Tờ lịch">{null}</WidgetFrame>);

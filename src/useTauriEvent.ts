import { listen } from "@tauri-apps/api/event";
import { useEffect, useRef } from "react";

/** Subscribes the latest `handler` to an event from the Rust side. */
export const useTauriEvent = <Payload = void>(
  name: string,
  handler: (payload: Payload) => unknown,
) => {
  const latest = useRef(handler);

  useEffect(() => {
    latest.current = handler;
  });

  useEffect(() => {
    const unlisten = listen<Payload>(name, (e) => latest.current(e.payload));
    return () => {
      unlisten.then((stop) => stop());
    };
  }, [name]);
};

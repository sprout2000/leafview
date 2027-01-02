import { getMessages } from "./api";

let messages: Record<string, string> = {};

/** Loads the messages in the language of the OS. */
export const loadMessages = async () => {
  messages = await getMessages();
};

export const t = (key: string) => messages[key] ?? key;

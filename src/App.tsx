import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";

type FriendInfo = {
  steamid: string;
  personaname: string;
  avatar: string;
  personastate: number;
};

export default function App() {
  const [friend, setFriend] = useState<FriendInfo | null>(null);

  useEffect(() => {
    const fetchFriend = () => {
      invoke<FriendInfo>("get_friend_info", {
        steamId: "76561198835244932",
      })
        .then(setFriend)
        .catch((err) => console.error("Fetch failed:", err));
    };

    fetchFriend();

    const interval = setInterval(fetchFriend, 5000);

    return () => clearInterval(interval);
  }, []);

  if (!friend) return <p>Loading...</p>;

  const status = ["Offline", "Online", "Busy", "Away", "Snooze", "Looking to trade", "Looking to play"];

  return (
    <div style={{ padding: "1rem", background: "#222", color: "#fff", fontFamily: "sans-serif" }}>
      <img src={friend.avatar} alt="Avatar" style={{ borderRadius: "50%" }} />
      <h2>{friend.personaname}</h2>
      <p>Status: {status[friend.personastate] || "Unknown"}</p>
    </div>
  );
}

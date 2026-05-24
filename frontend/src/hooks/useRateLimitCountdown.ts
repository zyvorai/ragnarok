import { useEffect, useState } from "react";

export function useRateLimitCountdown(seconds: number | undefined) {
  const [remaining, setRemaining] = useState(seconds ?? 0);

  useEffect(() => {
    if (seconds === undefined || seconds <= 0) {
      setRemaining(0);
      return;
    }
    setRemaining(seconds);
    let left = seconds;
    const id = window.setInterval(() => {
      left -= 1;
      setRemaining(left);
      if (left <= 0) {
        window.clearInterval(id);
      }
    }, 1000);
    return () => window.clearInterval(id);
  }, [seconds]);

  return remaining;
}

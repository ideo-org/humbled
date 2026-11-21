// Humbled Web UI Client (PRD v0.2)
(function () {
  const urlParams = new URLSearchParams(window.location.search);
  const sessionId = urlParams.get("session") || "";

  let selectedDirection = null;
  let remainingSeconds = 60;
  let timerInterval = null;
  let pollInterval = null;
  let isSubmitted = false;

  const elSessionId = document.getElementById("val-session-id");
  const elFingerprint = document.getElementById("val-fingerprint");
  const elDigest = document.getElementById("val-digest");
  const elTimer = document.getElementById("timer-val");
  const elBtnSubmit = document.getElementById("btn-submit");
  const elBtnCancel = document.getElementById("btn-cancel");
  const elChallengeCard = document.getElementById("challenge-card");

  const statusAuthorized = document.getElementById("status-authorized");
  const statusFailed = document.getElementById("status-failed");
  const statusExpired = document.getElementById("status-expired");
  const statusCancelled = document.getElementById("status-cancelled");

  function showTerminalState(state) {
    if (timerInterval) clearInterval(timerInterval);
    if (pollInterval) clearInterval(pollInterval);
    elChallengeCard.style.display = "none";

    statusAuthorized.style.display = "none";
    statusFailed.style.display = "none";
    statusExpired.style.display = "none";
    statusCancelled.style.display = "none";

    if (state === "Authorized" || state === "Completed") {
      statusAuthorized.style.display = "block";
    } else if (state === "Failed") {
      statusFailed.style.display = "block";
    } else if (state === "Expired") {
      statusExpired.style.display = "block";
    } else if (state === "Cancelled") {
      statusCancelled.style.display = "block";
    }
  }

  function renderBubbles(containerId, chars) {
    const container = document.getElementById(containerId);
    container.innerHTML = "";
    if (!chars || !chars.length) {
      container.innerHTML = "<span style='color:#64748b; font-size:12px;'>(none)</span>";
      return;
    }
    chars.forEach((c) => {
      const bubble = document.createElement("div");
      bubble.className = "char-bubble";
      bubble.textContent = c;
      container.appendChild(bubble);
    });
  }

  async function loadChallenge() {
    if (!sessionId) {
      elSessionId.textContent = "No session specified in URL (?session=...)";
      elSessionId.style.color = "#f87171";
      elChallengeCard.style.display = "none";
      return;
    }

    elSessionId.textContent = sessionId;

    try {
      const res = await fetch(`/api/challenge?session=${encodeURIComponent(sessionId)}`);
      const data = await res.json();

      if (!res.ok || !data.ok) {
        const errMsg = data.error || "Failed to load challenge";
        elDigest.textContent = errMsg;
        if (errMsg.toLowerCase().includes("expired")) {
          showTerminalState("Expired");
        } else if (errMsg.toLowerCase().includes("failed")) {
          showTerminalState("Failed");
        } else if (errMsg.toLowerCase().includes("cancel")) {
          showTerminalState("Cancelled");
        }
        return;
      }

      const c = data.data;
      elFingerprint.textContent = c.key_fingerprint || "N/A";
      elDigest.textContent = c.payload_digest || "N/A";

      renderBubbles("bubbles-red", c.color_groups.red);
      renderBubbles("bubbles-green", c.color_groups.green);
      renderBubbles("bubbles-blue", c.color_groups.blue);
      renderBubbles("bubbles-yellow", c.color_groups.yellow);

      remainingSeconds = c.timeout_remaining_secs || 60;
      elTimer.textContent = `${remainingSeconds}s`;

      if (timerInterval) clearInterval(timerInterval);
      timerInterval = setInterval(() => {
        remainingSeconds--;
        if (remainingSeconds <= 0) {
          clearInterval(timerInterval);
          elTimer.textContent = "0s";
          showTerminalState("Expired");
        } else {
          elTimer.textContent = `${remainingSeconds}s`;
        }
      }, 1000);

      startPolling();
    } catch (err) {
      elDigest.textContent = `Error connecting to backend UI server: ${err.message}`;
    }
  }

  function startPolling() {
    if (pollInterval) clearInterval(pollInterval);
    pollInterval = setInterval(async () => {
      if (isSubmitted) return;
      try {
        const res = await fetch(`/api/status?session=${encodeURIComponent(sessionId)}`);
        const data = await res.json();
        if (res.ok && data.ok) {
          const state = data.data.state;
          if (["Authorized", "Completed", "Failed", "Expired", "Cancelled"].includes(state)) {
            showTerminalState(state);
          }
        }
      } catch (e) {
        // Ignore polling glitches
      }
    }, 2000);
  }

  // Direction button click handlers
  document.querySelectorAll(".dir-btn").forEach((btn) => {
    btn.addEventListener("click", () => {
      document.querySelectorAll(".dir-btn").forEach((b) => b.classList.remove("active"));
      btn.classList.add("active");
      selectedDirection = btn.getAttribute("data-dir");
      elBtnSubmit.disabled = false;
    });
  });

  // Submit button
  elBtnSubmit.addEventListener("click", async () => {
    if (!selectedDirection || isSubmitted) return;
    isSubmitted = true;
    elBtnSubmit.disabled = true;
    elBtnSubmit.textContent = "Verifying with Microkernel...";
    document.querySelectorAll(".dir-btn").forEach((b) => (b.disabled = true));

    try {
      const res = await fetch("/api/response", {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({
          session_id: sessionId,
          round: 1,
          response: selectedDirection,
        }),
      });
      const data = await res.json();

      if (res.ok && data.ok) {
        const status = data.data.status;
        showTerminalState(status);
      } else {
        showTerminalState("Failed");
      }
    } catch (err) {
      alert("Error submitting response: " + err.message);
      isSubmitted = false;
      elBtnSubmit.disabled = false;
      elBtnSubmit.textContent = "Authorize Signature";
    }
  });

  // Cancel button
  elBtnCancel.addEventListener("click", async () => {
    if (confirm("Are you sure you want to cancel this SSH authorization request?")) {
      try {
        await fetch("/api/cancel", {
          method: "POST",
          headers: { "Content-Type": "application/json" },
          body: JSON.stringify({ session_id: sessionId }),
        });
        showTerminalState("Cancelled");
      } catch (e) {
        showTerminalState("Cancelled");
      }
    }
  });

  loadChallenge();
})();

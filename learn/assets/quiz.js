document.addEventListener("DOMContentLoaded", () => {
  document.querySelectorAll(".quiz[data-answer]").forEach((quiz) => {
    const correctIndex = Number(quiz.dataset.answer);
    const explanation = quiz.dataset.explanation || "";
    const feedback = quiz.querySelector(".quiz-feedback");
    const buttons = Array.from(quiz.querySelectorAll(".quiz-option"));

    buttons.forEach((btn, idx) => {
      btn.addEventListener("click", () => {
        buttons.forEach((b) => b.classList.remove("correct", "wrong"));
        if (idx === correctIndex) {
          btn.classList.add("correct");
          if (feedback) {
            feedback.textContent = explanation
              ? `Correct — ${explanation}`
              : "Correct.";
          }
        } else {
          btn.classList.add("wrong");
          if (feedback) {
            feedback.textContent = "Not quite — inspect the return type and ownership rules, then try another option.";
          }
        }
      });
    });
  });
});

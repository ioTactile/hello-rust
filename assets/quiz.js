// Markup: <div class="quiz" data-answer="N"> (N is 1-based) containing
// <p class="q">, <ol> of <li><button>, and <p class="feedback" data-ok data-ko>.
document.addEventListener("DOMContentLoaded", () => {
  const quizzes = [...document.querySelectorAll(".quiz")];
  const score = document.querySelector(".quiz-score");
  const firstTry = new Map();

  const renderScore = () => {
    if (!score) return;
    const right = [...firstTry.values()].filter(Boolean).length;
    score.textContent = `Premier essai : ${right} / ${firstTry.size} répondues (${quizzes.length} questions)`;
  };

  quizzes.forEach((quiz) => {
    const answer = Number(quiz.dataset.answer);
    const buttons = [...quiz.querySelectorAll("button")];
    const feedback = quiz.querySelector(".feedback");

    buttons.forEach((button, index) => {
      button.addEventListener("click", () => {
        const correct = index + 1 === answer;
        if (!firstTry.has(quiz)) firstTry.set(quiz, correct);
        button.classList.add(correct ? "ok" : "ko");
        button.disabled = true;
        feedback.className = `feedback ${correct ? "ok" : "ko"}`;
        feedback.textContent = correct ? feedback.dataset.ok : feedback.dataset.ko;
        if (correct) buttons.forEach((b) => (b.disabled = true));
        renderScore();
      });
    });
  });

  renderScore();
});

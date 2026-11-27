const board = document.querySelector("#board");
const graphics = board.getContext("2d");
const start = document.querySelector("#start");
const pause = document.querySelector("#pause");
const status = document.querySelector("#status");
const score = document.querySelector("#score");
const colors = ["#17241b", "#78b855", "#c6fc83", "#ff7069"];
const keys = new Map([
    ["ArrowUp", 0], ["w", 0], ["ArrowRight", 1], ["d", 1],
    ["ArrowDown", 2], ["s", 2], ["ArrowLeft", 3], ["a", 3],
]);

try {
    const response = await fetch("./retro_snake.wasm");
    if (!response.ok) throw new Error("Сначала выполни make web");
    const { instance } = await WebAssembly.instantiate(await response.arrayBuffer());
    const api = instance.exports;
    let running = false;
    let nextDirection = -1;
    let started = false;

    function render() {
        graphics.fillStyle = "#101613";
        graphics.fillRect(0, 0, board.width, board.height);
        for (let y = 0; y < 16; y++) {
            for (let x = 0; x < 16; x++) {
                graphics.fillStyle = colors[api.snake_tile(x, y)];
                graphics.fillRect(x * 20 + 1, y * 20 + 1, 18, 18);
            }
        }
        score.textContent = String(api.snake_score()).padStart(3, "0");
        const phase = api.snake_phase();
        status.textContent = phase === 1 ? "Игра окончена" : phase === 2 ? "Победа"
            : running ? "Игра идёт" : started ? "Пауза" : "Готово";
        pause.textContent = running ? "Пауза" : "Продолжить";
        pause.disabled = !started || phase !== 0;
        start.textContent = started ? "Заново" : "Начать";
    }

    function restart() {
        api.snake_reset(crypto.getRandomValues(new Uint32Array(1))[0]);
        nextDirection = -1;
        running = started = true;
        render();
    }

    start.addEventListener("click", restart);
    pause.addEventListener("click", () => {
        if (!started || api.snake_phase() !== 0) return;
        running = !running;
        nextDirection = -1;
        render();
    });
    for (const button of document.querySelectorAll("[data-dir]")) {
        button.addEventListener("click", () => { if (running) nextDirection = Number(button.dataset.dir); });
    }
    window.addEventListener("keydown", (event) => {
        if (event.ctrlKey || event.metaKey || event.altKey) return;
        const key = event.key.length === 1 ? event.key.toLowerCase() : event.key;
        if (keys.has(key)) {
            event.preventDefault();
            if (running) nextDirection = keys.get(key);
        } else if (key === " " && !event.repeat && event.target.tagName !== "BUTTON") {
            event.preventDefault();
            restart();
        } else if (key === "p" && !event.repeat) {
            pause.click();
        }
    });
    document.addEventListener("visibilitychange", () => {
        if (document.hidden && running) pause.click();
    });
    setInterval(() => {
        if (!running) return;
        api.snake_tick(nextDirection);
        nextDirection = -1;
        if (api.snake_phase() !== 0) running = false;
        render();
    }, 135);

    document.querySelector("#arch").textContent = "Wasm / " + api.snake_pointer_bits() + " bit";
    start.disabled = false;
    render();
} catch (error) {
    status.textContent = error.message;
    console.error(error);
}

// Follow each path by arc length so the couples travel at a steady speed.
const slider = document.querySelector("input");
const play = document.querySelector("button");
const clock = document.querySelector("output");
const couples = Array.from(document.querySelectorAll("#paths path"), (path, index) => {
  const marker = document.createElementNS(path.namespaceURI, "g");
  const color = path.getAttribute("stroke");
  marker.innerHTML = `
    <g class="pair" fill="${color}" stroke="#133845" stroke-width="3">
      <circle cy="-12" r="13"/>
      <circle cy="12" r="13" fill="#133845" stroke="${color}"/>
    </g>
    <text y="5" x="0" stroke="#133845" stroke-width="9" paint-order="stroke" fill="white">${index + 1}</text>`;
  document.querySelector("#couples").append(marker);
  return { path, marker, length: path.getTotalLength() };
});

function render() {
  const progress = slider.valueAsNumber / Number(slider.max);
  for (const { path, marker, length } of couples) {
    const distance = progress * length;
    const point = path.getPointAtLength(distance);
    const before = path.getPointAtLength(distance - 1);
    const after = path.getPointAtLength(distance + 1);
    const angle = Math.atan2(after.y - before.y, after.x - before.x) * 180 / Math.PI;
    marker.setAttribute("transform", `translate(${point.x},${point.y})`);
    marker.firstElementChild.setAttribute("transform", `rotate(${angle})`);
  }
  clock.value = `0:0${Math.floor(slider.valueAsNumber / 1000)} / 0:08`;
  slider.setAttribute("aria-valuetext", clock.value);
}

let frame;
function pause() {
  cancelAnimationFrame(frame);
  frame = undefined;
  play.setAttribute("aria-label", "Play formation preview");
  play.querySelector("path").setAttribute("d", "M5 3L17 10 5 17Z");
}

play.addEventListener("click", () => {
  if (frame !== undefined) return pause();
  if (slider.value === slider.max) slider.value = 0;
  play.setAttribute("aria-label", "Pause formation preview");
  play.querySelector("path").setAttribute("d", "M4 3H8V17H4ZM12 3H16V17H12Z");
  const start = performance.now() - slider.valueAsNumber;
  function tick(now) {
    slider.value = now - start;
    render();
    if (slider.value === slider.max) pause();
    else frame = requestAnimationFrame(tick);
  }
  frame = requestAnimationFrame(tick);
});
slider.addEventListener("input", () => { pause(); render(); });
render();

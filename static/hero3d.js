/* Redcells hero background — Three.js ember/particle field
 * Adapted from the Latent Stack hero effect (three.js r128).
 * Renders a lightweight, pointer-events-free canvas behind the homepage hero.
 * Pauses when off-screen to avoid wasting resources on other pages.
 */
(function () {
  const container = document.getElementById('hero3d');
  if (!container || !window.THREE) return;

  let W = container.clientWidth;
  let H = container.clientHeight;

  const scene = new THREE.Scene();
  const camera = new THREE.PerspectiveCamera(50, W / H, 0.1, 100);
  camera.position.set(0, 0, 12);

  const renderer = new THREE.WebGLRenderer({ antialias: true, alpha: true });
  renderer.setPixelRatio(Math.min(window.devicePixelRatio || 1, 2));
  renderer.setSize(W, H);
  container.appendChild(renderer.domElement);

  const group = new THREE.Group();
  scene.add(group);

  // Redcells palette: warm reds, muted amber, soft crimson.
  const PALETTE = [0xef4444, 0xf87171, 0xfca5a5, 0xfb7185, 0xff7b72];

  // Floating ember particles
  const EMBER_COUNT = 160;
  const emberGeo = new THREE.BufferGeometry();
  const emberPos = new Float32Array(EMBER_COUNT * 3);
  const emberData = [];
  for (let i = 0; i < EMBER_COUNT; i++) {
    const x = (Math.random() - 0.5) * 18;
    const y = (Math.random() - 0.5) * 14;
    const z = (Math.random() - 0.5) * 8;
    emberPos[i * 3] = x;
    emberPos[i * 3 + 1] = y;
    emberPos[i * 3 + 2] = z;
    emberData.push({
      x: x,
      y: y,
      z: z,
      speed: 0.2 + Math.random() * 0.6,
      drift: (Math.random() - 0.5) * 0.3,
      phase: Math.random() * Math.PI * 2,
      color: PALETTE[Math.floor(Math.random() * PALETTE.length)],
    });
  }
  emberGeo.setAttribute('position', new THREE.BufferAttribute(emberPos, 3));
  const emberMat = new THREE.PointsMaterial({
    color: 0xff7b72,
    size: 0.18,
    transparent: true,
    opacity: 0.85,
    sizeAttenuation: true,
  });
  const embers = new THREE.Points(emberGeo, emberMat);
  group.add(embers);

  // Fine wireframe ring lattice — subtle depth
  const latticeMat = new THREE.LineBasicMaterial({
    color: 0xef4444,
    transparent: true,
    opacity: 0.12,
  });
  const RINGS = 4;
  for (let i = 0; i < RINGS; i++) {
    const r = 3.5 + i * 1.4;
    const ringGeo = new THREE.RingGeometry(r - 0.02, r + 0.02, 64);
    const ring = new THREE.Mesh(
      ringGeo,
      new THREE.MeshBasicMaterial({
        color: 0xef4444,
        transparent: true,
        opacity: 0.05,
        side: THREE.DoubleSide,
      })
    );
    ring.rotation.x = Math.random() * Math.PI;
    ring.rotation.y = Math.random() * Math.PI;
    group.add(ring);

    // cross ring
    const lineGeo = new THREE.BufferGeometry();
    const linePos = new Float32Array([
      -r, 0, 0, r, 0, 0,
      0, -r, 0, 0, r, 0,
    ]);
    lineGeo.setAttribute('position', new THREE.BufferAttribute(linePos, 3));
    const lines = new THREE.LineSegments(lineGeo, latticeMat);
    lines.rotation.z = i * 0.4;
    group.add(lines);
  }

  // Soft pulsing radial glow quad behind everything
  const glowGeo = new THREE.PlaneGeometry(24, 24);
  const glowMat = new THREE.MeshBasicMaterial({
    color: 0xef4444,
    transparent: true,
    opacity: 0.06,
    side: THREE.DoubleSide,
  });
  const glow = new THREE.Mesh(glowGeo, glowMat);
  glow.position.z = -4;
  group.add(glow);

  function onResize() {
    W = container.clientWidth;
    H = container.clientHeight;
    camera.aspect = W / H;
    camera.updateProjectionMatrix();
    renderer.setSize(W, H);
  }
  window.addEventListener('resize', onResize);

  let mouseNX = 0;
  let mouseNY = 0;
  window.addEventListener('pointermove', function (e) {
    mouseNX = e.clientX / window.innerWidth - 0.5;
    mouseNY = e.clientY / window.innerHeight - 0.5;
  });

  let heroVisible = true;
  const observer = new IntersectionObserver(
    function (entries) {
      heroVisible = entries[0].isIntersecting;
    },
    { threshold: 0.01 }
  );
  observer.observe(container);

  let t = 0;
  function animate() {
    requestAnimationFrame(animate);
    if (!heroVisible) return;

    t += 0.016;

    group.rotation.y += 0.0012 + mouseNX * 0.0008;
    group.rotation.x += mouseNY * 0.0004;

    glow.material.opacity = 0.04 + 0.03 * Math.sin(t * 0.8);

    const positions = embers.geometry.attributes.position.array;
    for (let i = 0; i < EMBER_COUNT; i++) {
      const d = emberData[i];
      d.y += d.speed * 0.02;
      d.x += d.drift * 0.02 + Math.sin(t * 0.5 + d.phase) * 0.003;
      if (d.y > 8) {
        d.y = -7;
        d.x = (Math.random() - 0.5) * 18;
      }
      positions[i * 3] = d.x;
      positions[i * 3 + 1] = d.y;
      positions[i * 3 + 2] = d.z + Math.sin(t + d.phase) * 0.4;
    }
    embers.geometry.attributes.position.needsUpdate = true;

    renderer.render(scene, camera);
  }
  animate();
})();

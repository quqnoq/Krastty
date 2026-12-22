// Kirim isi keranjang ke layar pembeli lewat Firestore.
const FIREBASE = {
  apiKey: '__FIREBASE_API_KEY__',
  authDomain: 'krastty.firebaseapp.com',
  projectId: 'krastty',
};
const SDK = 'https://www.gstatic.com/firebasejs/10.14.1/';
const WEB = 'https://quqnoq.github.io/Krastty/';

let layarDb = null;
let layarLast = null;

function loadScript(src) {
  return new Promise((resolve, reject) => {
    const s = document.createElement('script');
    s.src = src;
    s.onload = resolve;
    s.onerror = () => { s.remove(); reject(new Error(src)); };
    document.head.appendChild(s);
  });
}

function layarConnect() {
  if (!layarDb) {
    layarDb = (async () => {
      for (const part of ['app', 'auth', 'firestore']) {
        await loadScript(SDK + 'firebase-' + part + '-compat.js');
      }
      if (!firebase.apps.length) firebase.initializeApp(FIREBASE);
      await firebase.auth().signInAnonymously();
      return firebase.firestore();
    })();
    layarDb.catch(() => { layarDb = null; });
  }
  return layarDb;
}

// Kode acak: hanya yang tahu tautannya bisa membuka layar toko ini.
function layarCode() {
  let code = localStorage.getItem('krastty_layar');
  if (!code) {
    const bytes = crypto.getRandomValues(new Uint8Array(12));
    code = Array.from(bytes, b => b.toString(16).padStart(2, '0')).join('');
    localStorage.setItem('krastty_layar', code);
  }
  return code;
}

function publishCart(json) {
  layarLast = json;
  layarConnect()
    .then(db => db.collection('layar').doc(layarCode()).set(JSON.parse(layarLast)))
    .catch(e => console.warn('Layar pembeli:', e));
}

async function showDisplayLink() {
  const url = WEB + 'layar.html?k=' + layarCode();
  try {
    await layarConnect();
    if (layarLast) await (await layarConnect()).collection('layar').doc(layarCode()).set(JSON.parse(layarLast));
  } catch (e) {
    alert('Layar pembeli belum tersambung: ' + (e.code || e.message));
    return;
  }
  prompt('Buka tautan ini di tablet atau monitor pembeli:', url);
}

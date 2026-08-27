export const MICROS_PER_UNIT = 1_000_000n;

export interface LineCalc {
  quantityMicros: number;
  unitPriceCents: number;
  subtotalCents: number;
  totalCents: number;
}

export interface DocTotals {
  subtotalCents: number;
  totalCents: number;
}

/**
 * Apskaičiuoja eilutės sumą su half-up apvalinimu iki cento
 */
export function calculateLineSubtotal(
  quantityMicros: number | bigint,
  unitPriceCents: number | bigint
): number {
  const qty = BigInt(quantityMicros);
  const price = BigInt(unitPriceCents);
  const product = qty * price;
  const half = MICROS_PER_UNIT / 2n;

  const rounded = product >= 0n
    ? (product + half) / MICROS_PER_UNIT
    : (product - half) / MICROS_PER_UNIT;

  return Number(rounded);
}

/**
 * Apskaičiuoja visus vienos eilutės dydžius (be PVM)
 */
export function calculateLine(
  quantityMicros: number,
  unitPriceCents: number
): LineCalc {
  const subtotalCents = calculateLineSubtotal(quantityMicros, unitPriceCents);

  return {
    quantityMicros,
    unitPriceCents,
    subtotalCents,
    totalCents: subtotalCents,
  };
}

/**
 * Apskaičiuoja dokumento sumas sumuojant eilutes
 */
export function calculateDocumentTotals(
  lines: { totalCents?: number; subtotalCents?: number }[]
): DocTotals {
  let totalCents = 0;

  for (const line of lines) {
    const val = line.totalCents ?? line.subtotalCents ?? 0;
    totalCents += val;
  }

  return {
    subtotalCents: totalCents,
    totalCents,
  };
}

/**
 * Formatuoja centus į EUR valiutos tekstą (pvz., 123456 -> "1 234,56 €")
 */
export function formatMoneyEur(cents: number | bigint): string {
  const c = BigInt(cents);
  const isNegative = c < 0n;
  const absCents = isNegative ? -c : c;
  const euros = absCents / 100n;
  const remainder = absCents % 100n;

  const eurosStr = euros.toString();
  let formattedEuros = '';
  const len = eurosStr.length;

  for (let i = 0; i < len; i++) {
    if (i > 0 && (len - i) % 3 === 0) {
      formattedEuros += ' ';
    }
    formattedEuros += eurosStr[i];
  }

  const prefix = isNegative ? '-' : '';
  const remStr = remainder.toString().padStart(2, '0');
  return `${prefix}${formattedEuros || '0'},${remStr} €`;
}

/**
 * Formatuoja mikrovienetus į skaitomą kiekį (pvz., 1500000 -> "1.5", 1000000 -> "1")
 */
export function formatQuantity(quantityMicros: number | bigint): string {
  const q = BigInt(quantityMicros);
  const isNegative = q < 0n;
  const absQ = isNegative ? -q : q;
  const whole = absQ / MICROS_PER_UNIT;
  const frac = absQ % MICROS_PER_UNIT;

  const prefix = isNegative ? '-' : '';
  if (frac === 0n) {
    return `${prefix}${whole.toString()}`;
  }

  const fracStr = frac.toString().padStart(6, '0').replace(/0+$/, '');
  return `${prefix}${whole.toString()}.${fracStr}`;
}

/**
 * Paverčia tekstinę EUR sumą (pvz., "12.34" arba "12,34") į centus
 */
export function parseMoneyCents(input: string): number {
  const cleaned = input.trim().replace(/\s/g, '').replace(',', '.');
  if (!cleaned) return 0;

  const parts = cleaned.split('.');
  if (parts.length > 2) throw new Error('Neteisingas sumos formatas');

  const isNegative = parts[0].startsWith('-');
  const wholeStr = parts[0].replace('-', '');
  if (!/^\d*$/.test(wholeStr)) throw new Error('Neteisingas sumos skaičius');
  const whole = wholeStr ? parseInt(wholeStr, 10) : 0;
  if (isNaN(whole)) throw new Error('Neteisingas sumos skaičius');

  let cents = 0;
  if (parts.length === 2) {
    const f = parts[1];
    if (!/^\d+$/.test(f)) throw new Error('Neteisingi centai');
    if (f.length === 1) {
      cents = parseInt(f, 10) * 10;
    } else if (f.length === 2) {
      cents = parseInt(f, 10);
    } else {
      throw new Error('Suma gali turėti tik 2 skaitmenis po kablelio');
    }
  }

  const total = whole * 100 + cents;
  return isNegative ? -total : total;
}

/**
 * Paverčia dešimtainį kiekį į mikrovienetus
 */
export function parseQuantityMicros(input: string): number {
  const cleaned = input.trim().replace(/\s/g, '').replace(',', '.');
  if (!cleaned) return 0;

  const parts = cleaned.split('.');
  if (parts.length > 2) throw new Error('Neteisingas kiekio formatas');

  const isNegative = parts[0].startsWith('-');
  const wholeStr = parts[0].replace('-', '');
  if (!/^\d*$/.test(wholeStr)) throw new Error('Neteisingas kiekis');
  const whole = wholeStr ? parseInt(wholeStr, 10) : 0;
  if (isNaN(whole)) throw new Error('Neteisingas kiekis');

  let frac = 0;
  if (parts.length === 2) {
    const f = parts[1];
    if (f && !/^\d+$/.test(f)) throw new Error('Neteisinga trupmeninė dalis');
    if (f.length > 6) throw new Error('Kiekis gali turėti ne daugiau kaip 6 skaitmenis po kablelio');
    frac = parseInt(f || '0', 10);
    frac *= 10 ** (6 - f.length);
  }

  const total = whole * 1_000_000 + frac;
  return isNegative ? -total : total;
}

/**
 * Paverčia valandų ir minučių kiekį (pvz. "12.55" -> 12 val. 55 min.) į mikrovienetus.
 * Dalį po kablelio traktuoja kaip minutes.
 */
export function parseTimeQuantityMicros(input: string): number {
  const cleaned = input.trim().replace(/\s/g, '').replace(',', '.');
  if (!cleaned) return 0;

  const parts = cleaned.split('.');
  if (parts.length > 2) throw new Error('Neteisingas laiko formatas');

  const isNegative = parts[0].startsWith('-');
  const wholeStr = parts[0].replace('-', '');
  const hours = wholeStr ? parseInt(wholeStr, 10) : 0;
  if (isNaN(hours)) throw new Error('Neteisingas valandų kiekis');

  let minutes = 0;
  if (parts.length === 2) {
    let mStr = parts[1];
    if (mStr.length === 1) mStr += '0'; // pvz. "12.5" -> 50 min. (nors vartotojas gal to nenorėtų, bet standartas)
    else if (mStr.length > 2) mStr = mStr.substring(0, 2);
    minutes = parseInt(mStr, 10);
    if (isNaN(minutes)) throw new Error('Neteisingas minučių kiekis');
    if (minutes > 59) throw new Error('Minutės negali viršyti 59');
  }

  const totalMinutes = hours * 60 + minutes;
  const total = Math.round((totalMinutes * 1_000_000) / 60);

  return isNegative ? -total : total;
}

/**
 * Formatuoja mikrovienetus atgal į laiko formatą (pvz. "12,55"),
 * kur kablelis atskiria valandas ir minutes.
 */
export function formatTimeQuantity(quantityMicros: number | bigint): string {
  const q = Number(quantityMicros);
  const isNegative = q < 0;
  const absQ = Math.abs(q);

  const totalMinutes = Math.round((absQ * 60) / 1_000_000);
  const hours = Math.floor(totalMinutes / 60);
  const minutes = totalMinutes % 60;

  const prefix = isNegative ? '-' : '';
  
  if (minutes === 0) {
    return `${prefix}${hours}`;
  }
  
  const minStr = minutes.toString().padStart(2, '0');
  return `${prefix}${hours},${minStr}`;
}

/**
 * Paverčia sumą į lietuvišką tekstą žodžiais
 */
export function amountInWordsLt(cents: number | bigint): string {
  const c = BigInt(cents);
  if (c === 0n) return 'Nulis eurų 00 ct';

  const isNegative = c < 0n;
  const absCents = isNegative ? -c : c;
  const euros = Number(absCents / 100n);
  const remainder = Number(absCents % 100n);

  const eurosWords = euros === 0 ? 'nulis eurų' : `${numberToWordsLt(euros)} ${getCurrencyForm(euros)}`;
  let result = isNegative ? `minus ${eurosWords}` : eurosWords;

  if (result.length > 0) {
    result = result.charAt(0).toUpperCase() + result.slice(1);
  }

  const remStr = remainder.toString().padStart(2, '0');
  return `${result} ${remStr} ct`;
}

function getCurrencyForm(n: number): string {
  const lastTwo = n % 100;
  const lastOne = n % 10;
  if (lastTwo >= 11 && lastTwo <= 19) return 'eurų';
  if (lastOne === 1) return 'euras';
  if (lastOne >= 2 && lastOne <= 9) return 'eurai';
  return 'eurų';
}

function numberToWordsLt(n: number): string {
  if (n === 0) return 'nulis';

  const ones = ['', 'vienas', 'du', 'trys', 'keturi', 'penki', 'šeši', 'septyni', 'aštuoni', 'devyni'];
  const teens = [
    'dešimt', 'vienuolika', 'dvylika', 'trylika', 'keturiolika', 'penkiolika',
    'šešiolika', 'septyniolika', 'aštuoniolika', 'devyniolika',
  ];
  const tens = [
    '', 'dešimt', 'dvidešimt', 'trisdešimt', 'keturiasdešimt', 'penkiasdešimt',
    'šešiasdešimt', 'septyniasdešimt', 'aštuoniasdešimt', 'devyniasdešimt',
  ];
  const hundreds = [
    '', 'šimtas', 'du šimtai', 'trys šimtai', 'keturi šimtai', 'penki šimtai',
    'šeši šimtai', 'septyni šimtai', 'aštuoni šimtai', 'devyni šimtai',
  ];

  const scales = [
    ['', '', ''],
    ['tūkstantis', 'tūkstančiai', 'tūkstančių'],
    ['milijonas', 'milijonai', 'milijonų'],
    ['milijardas', 'milijardai', 'milijardų'],
  ];

  const parts: string[] = [];
  let num = n;
  let scaleIdx = 0;

  while (num > 0 && scaleIdx < scales.length) {
    const chunk = num % 1000;
    if (chunk > 0) {
      const chunkWords: string[] = [];
      const h = Math.floor(chunk / 100);
      const rem = chunk % 100;
      const t = Math.floor(rem / 10);
      const o = rem % 10;

      if (h > 0) chunkWords.push(hundreds[h]);

      if (rem >= 10 && rem <= 19) {
        chunkWords.push(teens[rem - 10]);
      } else {
        if (t > 0) chunkWords.push(tens[t]);
        if (o > 0) chunkWords.push(ones[o]);
      }

      if (scaleIdx > 0) {
        let scaleWord = scales[scaleIdx][2];
        if (rem >= 11 && rem <= 19) {
          scaleWord = scales[scaleIdx][2];
        } else if (o === 1) {
          scaleWord = scales[scaleIdx][0];
        } else if (o >= 2 && o <= 9) {
          scaleWord = scales[scaleIdx][1];
        }
        chunkWords.push(scaleWord);
      }

      parts.unshift(chunkWords.join(' '));
    }
    num = Math.floor(num / 1000);
    scaleIdx++;
  }

  return parts.join(' ');
}

/**
 * Validuoja lietuvišką IBAN sąskaitos numerį
 */
export function validateIbanLt(iban: string): { isValid: boolean; message?: string } {
  const clean = iban.replace(/\s+/g, '').toUpperCase();
  if (clean.length !== 20) {
    return { isValid: false, message: 'Lietuviškas IBAN turi turėti 20 simbolių (LT...)' };
  }
  if (!clean.startsWith('LT')) {
    return { isValid: false, message: 'Lietuviškas IBAN privalo prasidėti "LT"' };
  }
  const digits = clean.slice(2);
  if (!/^\d{18}$/.test(digits)) {
    return { isValid: false, message: 'IBAN simboliai po LT privalo būti skaitmenys' };
  }
  return { isValid: true };
}

/**
 * Validuoja lietuvišką PVM mokėtojo kodą
 */
export function validateVatCodeLt(vatCode: string): { isValid: boolean; message?: string } {
  const clean = vatCode.replace(/\s+/g, '').toUpperCase();
  if (!clean.startsWith('LT')) {
    return { isValid: false, message: 'Lietuviškas PVM kodas privalo prasidėti "LT"' };
  }
  const digits = clean.slice(2);
  if (!/^\d{9}$/.test(digits) && !/^\d{12}$/.test(digits)) {
    return { isValid: false, message: 'PVM kodas privalo turėti 9 arba 12 skaitmenų po LT' };
  }
  return { isValid: true };
}

/**
 * Validuoja el. pašto adresą
 */
export function validateEmail(email: string): boolean {
  if (!email) return true; // Optional
  return /^[^\s@]+@[^\s@]+\.[^\s@]+$/.test(email);
}

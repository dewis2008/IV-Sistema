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
 * Validuoja el. pašto adresą
 */
export function validateEmail(email: string): boolean {
  if (!email) return true; // Optional
  return /^[^\s@]+@[^\s@]+\.[^\s@]+$/.test(email);
}

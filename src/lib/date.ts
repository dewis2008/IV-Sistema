/**
 * Grąžina šiandienos datą formatu YYYY-MM-DD
 */
export function getTodayDateString(): string {
  return formatLocalDate(new Date());
}

/** Formatuoja vietinę Date reikšmę į YYYY-MM-DD, nekeičiant jos į UTC. */
export function formatLocalDate(date: Date): string {
  const year = date.getFullYear();
  const month = String(date.getMonth() + 1).padStart(2, '0');
  const day = String(date.getDate()).padStart(2, '0');
  return `${year}-${month}-${day}`;
}

/**
 * Prideda n dienų prie datos
 */
export function addDaysToDate(dateStr: string, days: number): string {
  const date = new Date(dateStr);
  if (isNaN(date.getTime())) return dateStr;
  date.setDate(date.getDate() + days);
  const year = date.getFullYear();
  const month = String(date.getMonth() + 1).padStart(2, '0');
  const day = String(date.getDate()).padStart(2, '0');
  return `${year}-${month}-${day}`;
}

/**
 * Formatuoja ISO arba YYYY-MM-DD datą į lietuvišką formatą (pvz., 2026-08-26 -> 2026-08-26 arba 2026 m. rugpjūčio 26 d.)
 */
export function formatDateLt(dateStr?: string | null): string {
  if (!dateStr) return '-';
  return dateStr.split('T')[0];
}

/**
 * Grąžina einamojo mėnesio pirmą ir paskutinę dieną
 */
export function getCurrentMonthRange(): { dateFrom: string; dateTo: string } {
  const now = new Date();
  const year = now.getFullYear();
  const month = now.getMonth();

  const firstDay = new Date(year, month, 1);
  const lastDay = new Date(year, month + 1, 0);

  const format = (d: Date) => {
    const y = d.getFullYear();
    const m = String(d.getMonth() + 1).padStart(2, '0');
    const day = String(d.getDate()).padStart(2, '0');
    return `${y}-${m}-${day}`;
  };

  return {
    dateFrom: format(firstDay),
    dateTo: format(lastDay),
  };
}

/**
 * Grąžina einamųjų metų pradžią ir pabaigą
 */
export function getCurrentYearRange(): { dateFrom: string; dateTo: string } {
  const now = new Date();
  const year = now.getFullYear();
  return {
    dateFrom: `${year}-01-01`,
    dateTo: `${year}-12-31`,
  };
}

/** Grąžina klaidą, kai datos filtro rėžiai sudaro negaliojantį intervalą. */
export function getDateRangeError(dateFrom: string, dateTo: string): string | null {
  return dateFrom && dateTo && dateFrom > dateTo
    ? 'Pabaigos data negali būti ankstesnė už pradžios datą.'
    : null;
}

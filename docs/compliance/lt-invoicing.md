# Lietuvos Respublikos Sąskaitų Faktūrų Teisinis ir Funkcinis Reglamentas (VMI)

Šis dokumentas fiksuoja privalomus rekvizitus, skaičiavimo taisykles ir sistemos ribas individualios veiklos (ir mažų įmonių) sąskaitoms faktūroms Lietuvoje.

## 1. Teisinis pagrindas ir šaltiniai

- **LR Pridėtinės vertės mokesčio įstatymas (PVMĮ)** – 79, 80 str. (Sąskaitų faktūrų rekvizitai ir išrašymo tvarka).
- **LR Buhalterinės apskaitos įstatymas / Finansinės apskaitos įstatymas** – privalomi apskaitos dokumento rekvizitai.
- **VMI Išaiškinimai**:
  - [VMI Apskaitos dokumentai](https://www.vmi.lt/evmi/apskaitos-dokumentai3)
  - [VMI Reikalavimai dokumentavimui](https://www.vmi.lt/evmi/reikalavimai-dokumentavimui)

## 2. Privalomi Sąskaitos Faktūros Rekvizitai

Kiekvienoje išrašytoje sąskaitoje faktūroje (`issued`) privalo būti šie laukai:

| Rekvizitas | Aprašymas | Privalomumas (Ne PVM) | Privalomumas (PVM) |
|---|---|---|---|
| Dokumento pavadinimas | „SĄSKAITA FAKTŪRA“ arba „PVM SĄSKAITA FAKTŪRA“ arba „KREDITINĖ SĄSKAITA FAKTŪRA“ | Privaloma | Privaloma |
| Serija ir numeris | Didėjantis unikalus numeris pardavėjo serijoje (pvz., `IV-0001`) | Privaloma | Privaloma |
| Išrašymo data | Dokumento sudarymo data (`YYYY-MM-DD`) | Privaloma | Privaloma |
| Paslaugos / prekių suteikimo data | Jei nesutampa su išrašymo data | Privaloma | Privaloma |
| Pardavėjo duomenys | Vardas, pavardė / įmonės pavadinimas, kodas / IV pažymos numeris, adresas, PVM kodas (jei PVM mokėtojas) | Privaloma | Privaloma |
| Pirkėjo duomenys | Pavadinimas / vardas pavardė, juridinio asmens kodas (jei įmonė), PVM kodas (jei yra), adresas | Privaloma | Privaloma |
| Prekių / paslaugų pavadinimas | Aiškus suteiktų paslaugų ar prekių aprašymas | Privaloma | Privaloma |
| Matavimo vienetas ir kiekis | Vnt., val., kompl., mėn. ir tikslus kiekis (palaikomas mikro-kiekis: iki 6 skaitmenų po kablelio) | Privaloma | Privaloma |
| Vieneto kaina | Kaina be PVM (arba galutinė kaina ne PVM mokėtojui) centais | Privaloma | Privaloma |
| PVM tarifas ir suma | PVM tarifas (pvz., 21%, 9%, 5%, 0%) ir apskaičiuota PVM suma centais | Netaikoma / 0% | Privaloma |
| Teisinė nuoroda / pastaba | Pvz., „PVM neapmokestinama pagal PVMĮ ... str.“ arba „Atvirkštinis apmokestinimas“ | Rekomenduojama | Privaloma jei taikoma |
| Bendra mokėtina suma | Galutinė suma EUR centais skaičiais ir žodžiais | Privaloma | Privaloma |
| Apmokėjimo rekvizitai | Banko sąskaitos numeris (IBAN), banko pavadinimas, apmokėjimo terminas | Rekomenduojama | Rekomenduojama |

## 3. Matematikos ir Apvalinimo Taisyklės

1. **Centų tikslumas**: visi pinigų kiekiai saugomi `i64` sveikaisiais centais (pvz., 100,50 € = 10050 centų). Jokių `float` tipų!
2. **Kiekis**: saugomas mikrovienetais `quantity_micros` (`1 000 000 = 1.000000`).
3. **Eilutės sumos**:
   - `line_subtotal_cents = round_half_up(quantity_micros * unit_price_cents / 1_000_000)`
   - `line_tax_cents = round_half_up(line_subtotal_cents * tax_rate_basis_points / 10_000)`
   - `line_total_cents = line_subtotal_cents + line_tax_cents`
4. **Dokumento sumos**:
   - `subtotal_cents = sum(line_subtotal_cents)`
   - `tax_cents = sum(line_tax_cents)`
   - `total_cents = subtotal_cents + tax_cents`

## 4. Būsenų ir Nekintamumo (Immutability) Modelis

- `draft`: juodraštis, leidžiami bet kokie koregavimai, numeris NĖRA priskirtas.
- `issued`: galutinė sąskaita, priskiriamas unikalus serijos numeris atominiu būdu (`next_number` padidinamas), sukuriamas nekintamas pardavėjo, pirkėjo ir mokesčių JSON snapshot'as, įrašomas audit trail, sugeneruojamas deterministinis PDF.
- `issued` sąskaita negali būti trinamas ar modifikuojamas SQLite lygyje (apsaugota trigeriais).
- Klaidų taisymas atliekamas TIK išrašant susietą `credit_note` (Kreditinę sąskaitą faktūrą).

## 5. Sąmoningai Neįtrauktos Funkcijos (v1 ribos)

- Nėra tiesioginio i.SAF / i.APS XML eksporto (eksportuojamas standartinis CSV buhalterinėms programoms).
- Nėra kasos aparatų ar PPK (Pinigų priėmimo kvitų) integracijos.
- Nėra automatinių mokesčių deklaracijų teikimo (GPM311, PVM).
- Nėra internetinių mokėjimo vartų (Stripe, Kevin ir kt.) integracijos — tik offline atsiskaitymų registravimas.

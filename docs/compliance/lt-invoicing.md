# Lietuvos Respublikos Sąskaitų Faktūrų Teisinis ir Funkcinis Reglamentas (VMI)

Šis dokumentas fiksuoja sistemos palaikomus rekvizitus, skaičiavimo taisykles ir ribas individualios veiklos sąskaitoms faktūroms Lietuvoje.

## 1. Teisinis pagrindas ir šaltiniai

- **LR Buhalterinės apskaitos įstatymas / Finansinės apskaitos įstatymas** – privalomi apskaitos dokumento rekvizitai.
- **VMI Išaiškinimai**:
  - [VMI Apskaitos dokumentai](https://www.vmi.lt/evmi/apskaitos-dokumentai3)
  - [VMI Reikalavimai dokumentavimui](https://www.vmi.lt/evmi/reikalavimai-dokumentavimui)

## 2. Privalomi Sąskaitos Faktūros Rekvizitai

Kiekvienoje išrašytoje sąskaitoje faktūroje (`issued`) privalo būti šie laukai:

| Rekvizitas | Aprašymas | Privalomumas |
|---|---|---|
| Dokumento pavadinimas | „SĄSKAITA FAKTŪRA“ arba „KREDITINĖ SĄSKAITA FAKTŪRA“ | Privaloma |
| Serija ir numeris | Didėjantis unikalus numeris pardavėjo serijoje (pvz., `IV-0001`) | Privaloma |
| Išrašymo data | Dokumento sudarymo data (`YYYY-MM-DD`) | Privaloma |
| Paslaugos / prekių suteikimo data | Jei nesutampa su išrašymo data | Privaloma |
| Pardavėjo duomenys | Vardas, pavardė / įmonės pavadinimas, kodas / IV pažymos numeris ir adresas | Privaloma |
| Pirkėjo duomenys | Pavadinimas / vardas pavardė, juridinio asmens kodas (jei įmonė) ir adresas | Privaloma |
| Prekių / paslaugų pavadinimas | Aiškus suteiktų paslaugų ar prekių aprašymas | Privaloma |
| Matavimo vienetas ir kiekis | Vnt., val., kompl., mėn. ir tikslus kiekis (palaikomas mikro-kiekis: iki 6 skaitmenų po kablelio) | Privaloma |
| Vieneto kaina | Vieneto kaina centais | Privaloma |
| Bendra mokėtina suma | Galutinė suma EUR centais skaičiais ir žodžiais | Privaloma |
| Apmokėjimo rekvizitai | Banko sąskaitos numeris (IBAN), banko pavadinimas, apmokėjimo terminas | Rekomenduojama |

## 3. Matematikos ir Apvalinimo Taisyklės

1. **Centų tikslumas**: visi pinigų kiekiai saugomi `i64` sveikaisiais centais (pvz., 100,50 € = 10050 centų). Jokių `float` tipų!
2. **Kiekis**: saugomas mikrovienetais `quantity_micros` (`1 000 000 = 1.000000`).
3. **Eilutės sumos**:
   - `line_total_cents = round_half_up(quantity_micros * unit_price_cents / 1_000_000)`
4. **Dokumento sumos**:
   - `total_cents = sum(line_total_cents)`

## 4. Būsenų ir Nekintamumo (Immutability) Modelis

- `draft`: juodraštis, leidžiami bet kokie koregavimai, numeris NĖRA priskirtas.
- `issued`: galutinė sąskaita, priskiriamas unikalus serijos numeris atominiu būdu (`next_number` padidinamas), sukuriamas nekintamas pardavėjo ir pirkėjo JSON snapshot'as, įrašomas audit trail, sugeneruojamas deterministinis PDF.
- `issued` sąskaita negali būti trinamas ar modifikuojamas SQLite lygyje (apsaugota trigeriais).
- Klaidų taisymas atliekamas TIK išrašant susietą `credit_note` (Kreditinę sąskaitą faktūrą).

## 5. Sąmoningai Neįtrauktos Funkcijos (v1 ribos)

- Nėra tiesioginio i.SAF / i.APS XML eksporto (eksportuojamas standartinis CSV buhalterinėms programoms).
- Nėra kasos aparatų ar PPK (Pinigų priėmimo kvitų) integracijos.
- Nėra automatinių mokesčių deklaracijų teikimo.
- Nėra internetinių mokėjimo vartų (Stripe, Kevin ir kt.) integracijos — tik offline atsiskaitymų registravimas.

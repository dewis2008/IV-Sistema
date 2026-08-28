import * as React from 'react';
import { CalendarDays } from 'lucide-react';
import { formatLocalDate } from '@/lib/date';
import { cn } from '@/lib/utils';

export interface InputProps extends React.InputHTMLAttributes<HTMLInputElement> {}

const Input = React.forwardRef<HTMLInputElement, InputProps>(
  ({ className, type, ...props }, ref) => {
    return (
      <input
        type={type}
        className={cn(
          'flex h-8 w-full rounded-md border border-input bg-background px-2.5 py-1 text-xs shadow-sm ring-offset-background file:border-0 file:bg-transparent file:text-xs file:font-medium placeholder:text-muted-foreground focus-visible:outline-none focus-visible:ring-1 focus-visible:ring-ring disabled:cursor-not-allowed disabled:opacity-50',
          className
        )}
        ref={ref}
        {...props}
      />
    );
  }
);
Input.displayName = 'Input';

export interface DateInputProps extends Omit<React.InputHTMLAttributes<HTMLInputElement>, 'type'> {}

const DateInput = React.forwardRef<HTMLInputElement, DateInputProps>(
  ({ className, value, min, max, disabled, onChange, ...props }, ref) => {
    const displayValue = typeof value === 'string' ? value.replaceAll('-', '/') : '';
    const selectedDate = typeof value === 'string' && value ? new Date(`${value}T00:00:00`) : new Date();
    const [isOpen, setIsOpen] = React.useState(false);
    const [month, setMonth] = React.useState(() => new Date(selectedDate.getFullYear(), selectedDate.getMonth(), 1));
    const inputRef = React.useRef<HTMLInputElement>(null);

    React.useEffect(() => {
      setMonth(new Date(selectedDate.getFullYear(), selectedDate.getMonth(), 1));
    }, [value]);

    React.useImperativeHandle(ref, () => inputRef.current as HTMLInputElement);

    const selectDate = (date: Date) => {
      const nextValue = formatLocalDate(date);
      if ((min && nextValue < min) || (max && nextValue > max)) return;
      onChange?.({ target: { value: nextValue } } as React.ChangeEvent<HTMLInputElement>);
      setIsOpen(false);
    };

    const daysInMonth = new Date(month.getFullYear(), month.getMonth() + 1, 0).getDate();
    const firstDay = (new Date(month.getFullYear(), month.getMonth(), 1).getDay() + 6) % 7;
    const weekdays = ['Pr', 'An', 'Tr', 'Kt', 'Pn', 'Št', 'Sk'];

    return (
      <div className={cn('relative', className)}>
        <button
          type="button"
          disabled={disabled}
          onClick={() => setIsOpen((open) => !open)}
          className="flex h-8 w-full items-center rounded-md border border-input bg-background px-2.5 py-1 pr-8 text-left text-xs shadow-sm focus-visible:outline-none focus-visible:ring-1 focus-visible:ring-ring disabled:cursor-not-allowed disabled:opacity-50"
        >
          {displayValue}
        </button>
        <CalendarDays aria-hidden="true" className="pointer-events-none absolute right-2.5 top-1/2 h-3.5 w-3.5 -translate-y-1/2 text-muted-foreground" />
        <input ref={inputRef} type="hidden" value={value} {...props} />
        {isOpen && (
          <div className="absolute z-50 mt-1 w-64 rounded-md border border-input bg-background p-3 shadow-lg">
            <div className="mb-3 flex items-center justify-between text-xs font-medium capitalize">
              <button type="button" aria-label="Ankstesnis mėnuo" onClick={() => setMonth(new Date(month.getFullYear(), month.getMonth() - 1, 1))}>‹</button>
              <span>{month.toLocaleString('lt-LT', { month: 'long' })}</span>
              <input
                type="number"
                aria-label="Metai"
                value={month.getFullYear()}
                onChange={(event) => {
                  const year = Number(event.target.value);
                  if (Number.isInteger(year) && year >= 1 && year <= 9999) setMonth(new Date(year, month.getMonth(), 1));
                }}
                className="w-14 bg-transparent text-center text-xs font-medium focus:outline-none"
              />
              <button type="button" aria-label="Kitas mėnuo" onClick={() => setMonth(new Date(month.getFullYear(), month.getMonth() + 1, 1))}>›</button>
            </div>
            <div className="grid grid-cols-7 gap-1 text-center text-[10px] text-muted-foreground">
              {weekdays.map((day) => <span key={day}>{day}</span>)}
            </div>
            <div className="mt-1 grid grid-cols-7 gap-1">
              {Array.from({ length: firstDay + daysInMonth }, (_, index) => {
                if (index < firstDay) return <span key={`empty-${index}`} />;
                const day = index - firstDay + 1;
                const date = new Date(month.getFullYear(), month.getMonth(), day);
                const dateValue = formatLocalDate(date);
                const isSelected = dateValue === value;
                const unavailable = !!((min && dateValue < min) || (max && dateValue > max));
                return <button key={day} type="button" disabled={unavailable} onClick={() => selectDate(date)} className={cn('h-7 rounded text-xs hover:bg-muted disabled:cursor-not-allowed disabled:opacity-30', isSelected && 'bg-primary text-primary-foreground hover:bg-primary')}>{day}</button>;
              })}
            </div>
          </div>
        )}
      </div>
    );
  }
);
DateInput.displayName = 'DateInput';

export { DateInput, Input };

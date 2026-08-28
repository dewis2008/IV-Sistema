import * as React from 'react';
import { CalendarDays } from 'lucide-react';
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
  ({ className, value, ...props }, ref) => {
    const displayValue = typeof value === 'string' ? value.replaceAll('-', '/') : '';

    return (
      <div className={cn('relative focus-within:rounded-md focus-within:ring-1 focus-within:ring-ring', className)}>
        <Input
          type="text"
          value={displayValue}
          readOnly
          tabIndex={-1}
          aria-hidden="true"
          className="h-full w-full pointer-events-none pr-8"
        />
        <CalendarDays aria-hidden="true" className="pointer-events-none absolute right-2.5 top-1/2 h-3.5 w-3.5 -translate-y-1/2 text-muted-foreground" />
        <input ref={ref} type="date" value={value} className="absolute inset-0 h-full w-full cursor-pointer opacity-0" {...props} />
      </div>
    );
  }
);
DateInput.displayName = 'DateInput';

export { DateInput, Input };

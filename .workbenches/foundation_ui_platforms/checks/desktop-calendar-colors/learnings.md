# Desktop calendar and color input findings

Calendar keys use each named date value to choose the next position.
This keeps week navigation accurate across month boundaries and skips disabled dates.
The date control returns a complete range only after it accepts both endpoints.

Color channels reuse the existing bounded slider and its keyboard event.
Each accepted channel edit changes one part of the stored color and updates the same hexadecimal field.

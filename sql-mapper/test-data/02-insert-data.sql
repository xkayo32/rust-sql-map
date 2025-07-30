USE TestDB;
GO

-- Insere Departamentos
INSERT INTO HR.Departments (DepartmentName, Budget) VALUES
('Executive', 500000),
('Sales', 300000),
('Marketing', 200000),
('IT', 400000),
('Human Resources', 150000),
('Finance', 250000),
('Operations', 350000),
('Customer Service', 180000);

-- Insere Employees (com hierarquia)
INSERT INTO HR.Employees (FirstName, LastName, Email, Phone, HireDate, Salary, DepartmentID, ManagerID) VALUES
('John', 'Smith', 'john.smith@company.com', '555-0101', '2020-01-15', 150000, 1, NULL),
('Jane', 'Doe', 'jane.doe@company.com', '555-0102', '2020-02-01', 120000, 2, 1),
('Michael', 'Johnson', 'michael.johnson@company.com', '555-0103', '2020-03-15', 110000, 3, 1),
('Sarah', 'Williams', 'sarah.williams@company.com', '555-0104', '2020-04-01', 130000, 4, 1),
('Robert', 'Brown', 'robert.brown@company.com', '555-0105', '2020-05-15', 90000, 5, 1),
('Emily', 'Davis', 'emily.davis@company.com', '555-0106', '2020-06-01', 95000, 6, 1),
('David', 'Miller', 'david.miller@company.com', '555-0107', '2020-07-15', 85000, 2, 2),
('Lisa', 'Wilson', 'lisa.wilson@company.com', '555-0108', '2020-08-01', 80000, 2, 2),
('James', 'Moore', 'james.moore@company.com', '555-0109', '2020-09-15', 75000, 3, 3),
('Maria', 'Taylor', 'maria.taylor@company.com', '555-0110', '2020-10-01', 70000, 3, 3),
('William', 'Anderson', 'william.anderson@company.com', '555-0111', '2021-01-15', 90000, 4, 4),
('Jennifer', 'Thomas', 'jennifer.thomas@company.com', '555-0112', '2021-02-01', 85000, 4, 4),
('Christopher', 'Jackson', 'chris.jackson@company.com', '555-0113', '2021-03-15', 65000, 7, 6),
('Amanda', 'White', 'amanda.white@company.com', '555-0114', '2021-04-01', 60000, 8, 6),
('Daniel', 'Harris', 'daniel.harris@company.com', '555-0115', '2021-05-15', 72000, 2, 7);

-- Atualiza ManagerID dos departamentos
UPDATE HR.Departments SET ManagerID = 1 WHERE DepartmentID = 1;
UPDATE HR.Departments SET ManagerID = 2 WHERE DepartmentID = 2;
UPDATE HR.Departments SET ManagerID = 3 WHERE DepartmentID = 3;
UPDATE HR.Departments SET ManagerID = 4 WHERE DepartmentID = 4;
UPDATE HR.Departments SET ManagerID = 5 WHERE DepartmentID = 5;
UPDATE HR.Departments SET ManagerID = 6 WHERE DepartmentID = 6;
UPDATE HR.Departments SET ManagerID = 13 WHERE DepartmentID = 7;
UPDATE HR.Departments SET ManagerID = 14 WHERE DepartmentID = 8;

-- Insere histórico de trabalho
INSERT INTO HR.JobHistory (EmployeeID, DepartmentID, JobTitle, StartDate, EndDate, Salary) VALUES
(7, 8, 'Customer Service Rep', '2020-07-15', '2021-06-30', 55000),
(7, 2, 'Sales Representative', '2021-07-01', NULL, 85000),
(11, 7, 'Junior Developer', '2021-01-15', '2022-06-30', 70000),
(11, 4, 'Senior Developer', '2022-07-01', NULL, 90000);

-- Insere Categorias
INSERT INTO Inventory.Categories (CategoryName, Description) VALUES
('Electronics', 'Electronic devices and accessories'),
('Clothing', 'Apparel and fashion items'),
('Books', 'Books and publications'),
('Home & Garden', 'Home improvement and garden supplies'),
('Sports & Outdoors', 'Sporting goods and outdoor equipment'),
('Toys & Games', 'Toys, games, and hobbies'),
('Food & Beverages', 'Food items and beverages'),
('Health & Beauty', 'Health and beauty products');

-- Insere Fornecedores
INSERT INTO Inventory.Suppliers (CompanyName, ContactName, ContactTitle, Phone, Email, Address, City, State, PostalCode) VALUES
('TechSupply Inc', 'Mark Johnson', 'Sales Manager', '555-1001', 'sales@techsupply.com', '123 Tech St', 'San Jose', 'CA', '95110'),
('Fashion Wholesale', 'Anna Lee', 'Account Manager', '555-1002', 'orders@fashionwholesale.com', '456 Fashion Ave', 'New York', 'NY', '10001'),
('Book Distributors LLC', 'Tom Wilson', 'Operations Manager', '555-1003', 'info@bookdist.com', '789 Library Ln', 'Chicago', 'IL', '60601'),
('Home Essentials Co', 'Sarah Brown', 'Purchasing Agent', '555-1004', 'supply@homeessentials.com', '321 Home Blvd', 'Dallas', 'TX', '75201'),
('Sports Direct', 'Mike Davis', 'Director', '555-1005', 'wholesale@sportsdirect.com', '654 Athletic Way', 'Denver', 'CO', '80201'),
('Toy World Suppliers', 'Lisa Garcia', 'Sales Rep', '555-1006', 'orders@toyworld.com', '987 Play St', 'Los Angeles', 'CA', '90001'),
('Gourmet Foods Inc', 'Chef Roberto', 'Head Buyer', '555-1007', 'orders@gourmetfoods.com', '147 Culinary Ct', 'Seattle', 'WA', '98101'),
('Beauty Plus', 'Emma White', 'Product Manager', '555-1008', 'info@beautyplus.com', '258 Glamour Rd', 'Miami', 'FL', '33101');

-- Insere Produtos
INSERT INTO Inventory.Products (ProductName, CategoryID, SupplierID, UnitPrice, UnitsInStock, UnitsOnOrder, ReorderLevel, SKU, Weight) VALUES
-- Electronics
('Laptop Pro 15"', 1, 1, 1299.99, 50, 10, 20, 'ELEC-LAP-001', 2.5),
('Wireless Mouse', 1, 1, 29.99, 200, 0, 50, 'ELEC-MOU-001', 0.1),
('4K Monitor 27"', 1, 1, 399.99, 75, 25, 30, 'ELEC-MON-001', 5.2),
('Bluetooth Headphones', 1, 1, 79.99, 150, 0, 40, 'ELEC-HEA-001', 0.3),
('USB-C Hub', 1, 1, 49.99, 100, 20, 30, 'ELEC-HUB-001', 0.2),
-- Clothing
('Cotton T-Shirt', 2, 2, 19.99, 300, 50, 100, 'CLTH-TSH-001', 0.2),
('Denim Jeans', 2, 2, 59.99, 200, 0, 80, 'CLTH-JEA-001', 0.8),
('Running Shoes', 2, 2, 89.99, 150, 30, 60, 'CLTH-SHO-001', 1.0),
('Winter Jacket', 2, 2, 149.99, 80, 20, 40, 'CLTH-JAC-001', 1.5),
('Baseball Cap', 2, 2, 24.99, 250, 0, 80, 'CLTH-CAP-001', 0.1),
-- Books
('Programming Guide', 3, 3, 39.99, 100, 20, 40, 'BOOK-PRG-001', 1.2),
('Cooking Masterclass', 3, 3, 29.99, 80, 0, 30, 'BOOK-COO-001', 0.9),
('Mystery Novel', 3, 3, 14.99, 200, 50, 80, 'BOOK-MYS-001', 0.4),
('Business Strategy', 3, 3, 49.99, 60, 10, 25, 'BOOK-BUS-001', 1.1),
('Children Picture Book', 3, 3, 12.99, 150, 0, 60, 'BOOK-CHI-001', 0.3),
-- Home & Garden
('LED Light Bulbs (4-pack)', 4, 4, 19.99, 300, 100, 100, 'HOME-LED-001', 0.3),
('Garden Hose 50ft', 4, 4, 39.99, 80, 0, 30, 'HOME-HOS-001', 3.5),
('Tool Set 120pc', 4, 4, 79.99, 50, 20, 20, 'HOME-TOO-001', 5.0),
('Plant Fertilizer', 4, 4, 14.99, 200, 0, 80, 'HOME-FER-001', 2.0),
('Security Camera', 4, 4, 89.99, 60, 15, 25, 'HOME-CAM-001', 0.5),
-- Sports
('Yoga Mat', 5, 5, 29.99, 150, 30, 60, 'SPRT-YOG-001', 1.2),
('Dumbbell Set', 5, 5, 99.99, 40, 10, 20, 'SPRT-DUM-001', 20.0),
('Tennis Racket', 5, 5, 79.99, 60, 0, 25, 'SPRT-TEN-001', 0.4),
('Basketball', 5, 5, 24.99, 100, 20, 40, 'SPRT-BAS-001', 0.6),
('Camping Tent', 5, 5, 149.99, 30, 10, 15, 'SPRT-TEN-002', 4.5);

-- Insere Clientes
INSERT INTO Sales.Customers (CompanyName, ContactName, ContactEmail, Phone, Address, City, State, PostalCode, CreditLimit) VALUES
('ABC Corporation', 'Alice Johnson', 'alice@abc.com', '555-2001', '100 Corporate Blvd', 'Boston', 'MA', '02101', 50000),
('XYZ Industries', 'Bob Smith', 'bob@xyz.com', '555-2002', '200 Industrial Way', 'Houston', 'TX', '77001', 75000),
('Global Trade LLC', 'Carol White', 'carol@globaltrade.com', '555-2003', '300 Commerce St', 'Atlanta', 'GA', '30301', 100000),
('Local Retail Store', 'David Brown', 'david@localretail.com', '555-2004', '400 Main St', 'Phoenix', 'AZ', '85001', 25000),
('Online Marketplace', 'Eve Davis', 'eve@marketplace.com', '555-2005', '500 Digital Ave', 'San Francisco', 'CA', '94101', 150000),
('Tech Startup Inc', 'Frank Miller', 'frank@techstartup.com', '555-2006', '600 Innovation Dr', 'Austin', 'TX', '78701', 40000),
('Fashion Boutique', 'Grace Wilson', 'grace@boutique.com', '555-2007', '700 Style Ln', 'Los Angeles', 'CA', '90001', 30000),
('Sports Equipment Co', 'Henry Moore', 'henry@sportsequip.com', '555-2008', '800 Athletic Rd', 'Denver', 'CO', '80201', 60000),
('Home Improvement Store', 'Iris Taylor', 'iris@homeimprove.com', '555-2009', '900 Builder Blvd', 'Nashville', 'TN', '37201', 80000),
('Restaurant Chain', 'Jack Anderson', 'jack@restaurant.com', '555-2010', '1000 Dining Dr', 'Orlando', 'FL', '32801', 45000);

-- Insere Pedidos
DECLARE @OrderDate DATETIME2 = DATEADD(MONTH, -6, GETDATE());
DECLARE @i INT = 1;

WHILE @i <= 50
BEGIN
    INSERT INTO Sales.Orders (CustomerID, EmployeeID, OrderDate, RequiredDate, ShippedDate, ShipAddress, ShipCity, ShipState, ShipPostalCode, OrderStatus)
    VALUES (
        ((@i % 10) + 1), -- CustomerID (1-10)
        (((@i + 6) % 8) + 7), -- EmployeeID (7-14, sales staff)
        DATEADD(DAY, @i * 3, @OrderDate),
        DATEADD(DAY, (@i * 3) + 14, @OrderDate),
        CASE WHEN @i < 40 THEN DATEADD(DAY, (@i * 3) + 3, @OrderDate) ELSE NULL END,
        'Ship Address ' + CAST(@i AS VARCHAR),
        CASE (@i % 5) 
            WHEN 0 THEN 'Boston'
            WHEN 1 THEN 'Houston'
            WHEN 2 THEN 'Atlanta'
            WHEN 3 THEN 'Phoenix'
            ELSE 'Denver'
        END,
        CASE (@i % 5) 
            WHEN 0 THEN 'MA'
            WHEN 1 THEN 'TX'
            WHEN 2 THEN 'GA'
            WHEN 3 THEN 'AZ'
            ELSE 'CO'
        END,
        CAST(10000 + @i AS VARCHAR),
        CASE 
            WHEN @i < 40 THEN 'Delivered'
            WHEN @i < 45 THEN 'Shipped'
            ELSE 'Processing'
        END
    );
    
    SET @i = @i + 1;
END;

-- Insere detalhes dos pedidos
DECLARE @OrderID INT = 1;
DECLARE @ProductCount INT;
DECLARE @j INT;

WHILE @OrderID <= 50
BEGIN
    SET @ProductCount = (ABS(CHECKSUM(NEWID())) % 5) + 1; -- 1-5 produtos por pedido
    SET @j = 1;
    
    WHILE @j <= @ProductCount
    BEGIN
        INSERT INTO Sales.OrderDetails (OrderID, ProductID, Quantity, UnitPrice, Discount)
        SELECT 
            @OrderID,
            (ABS(CHECKSUM(NEWID())) % 25) + 1, -- ProductID aleatório (1-25)
            (ABS(CHECKSUM(NEWID())) % 10) + 1, -- Quantidade (1-10)
            p.UnitPrice,
            CASE 
                WHEN ABS(CHECKSUM(NEWID())) % 10 = 0 THEN 10 -- 10% de chance de 10% desconto
                WHEN ABS(CHECKSUM(NEWID())) % 20 = 0 THEN 5  -- 5% de chance de 5% desconto
                ELSE 0
            END
        FROM Inventory.Products p
        WHERE p.ProductID = (ABS(CHECKSUM(NEWID())) % 25) + 1;
        
        SET @j = @j + 1;
    END;
    
    -- Atualiza o total do pedido
    UPDATE Sales.Orders
    SET TotalAmount = (
        SELECT SUM(LineTotal)
        FROM Sales.OrderDetails
        WHERE OrderID = @OrderID
    )
    WHERE OrderID = @OrderID;
    
    SET @OrderID = @OrderID + 1;
END;

PRINT 'Test data inserted successfully!';